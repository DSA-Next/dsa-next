#requires -Version 5.1
<#
  DSA Next - full offline source build.

  * Finds Visual Studio Build Tools + newest Windows SDK, loads the MSVC env.
  * Builds the DSA Next UI binaries from the root Cargo.toml:
      DsaSettings.exe     <- src\ui\dsasettingui.rs  (settings UI)
      dsa-next-window.exe <- src\ui\dsawindowui.rs   (Hive window test shell)
  * Builds the real upstream DSA host from src\Cargo.toml (with dsx\):
      dsa-hostd.exe, dsa-wm.exe, dsa-gfx.exe, dsa-tray.exe, dsa-app-window.exe,
      dsa-portable.exe, dsa.exe (CLI), dsa-kernel.exe, dsa-process.exe,
      dsa-notice.exe, dsa-app.exe
  * Lays out ONE install directory (dist\DSA Next\ and, with -Install,
    C:\Program Files\DSA Next\):
      DsaSettings.exe lives in settings\ beside dsa.exe
      assets\ is one shared runtime folder beside the EXEs (never embedded)
      dsa-hostd.json / installed-package.json / dsa-next-state.json hold all paths
  * Patches version info and Authenticode-signs EVERY EXE with DSA Next's own key.
  * Builds the original DSA setup flow (WiX 5 MSI + Burn setup.exe carrying the
    setup-ui screens) into dist\DSA Next Setup.exe, then signs it too. The
    program folder and data folder are both freely selectable and default to the
    single C:\Program Files\DSA Next\ directory (never ProgramData).

  Usage:
    powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Offline
    powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Offline -Install
    powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Online   # not used by build.bat --online
#>
param(
    [switch]$Offline,
    [switch]$Online,
    [switch]$DebugBuild,
    [switch]$Install,
    # Kept for compatibility with older build.bat calls.
    [switch]$OwnSetup,
    [switch]$NsiSetup,
    [switch]$SkipSetup,
    [string]$InstallDir = 'C:\Program Files\DSA Next',
    [string]$Version = '1.2.0',
    [string]$GfxstreamBackend = '',
    [string]$Kernel = '',
    [string]$ImageDir = '',
    [string]$AvbKey = '',
    [string]$ListUrl = '',
    [string[]]$TrustedKey = @(),
    [string]$ProgramListUrl = '',
    [string]$PrereleaseProgramListUrl = '',
    [string]$Channel = ''
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Write-Utf8NoBom([string]$Path, [string]$Text) {
    $dir = [System.IO.Path]::GetDirectoryName($Path)
    if ($dir -and -not (Test-Path -LiteralPath $dir)) {
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
    }
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($Path, $Text, $utf8)
}

function Find-VsDevCmd {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    $candidates = @()
    if (Test-Path $vswhere) {
        $paths = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
        foreach ($p in $paths) {
            if ($p) { $candidates += (Join-Path $p 'Common7\Tools\VsDevCmd.bat') }
            if ($p) { $candidates += (Join-Path $p 'VC\Auxiliary\Build\vcvars64.bat') }
        }
    }
    foreach ($edition in 'BuildTools', 'Community', 'Professional', 'Enterprise') {
        $candidates += "C:\Program Files (x86)\Microsoft Visual Studio\2022\$edition\VC\Auxiliary\Build\vcvars64.bat"
        $candidates += "C:\Program Files\Microsoft Visual Studio\2022\$edition\VC\Auxiliary\Build\vcvars64.bat"
    }
    foreach ($c in $candidates) {
        if (Test-Path $c) { return $c }
    }
    return $null
}

function Get-DsaToolsRoot {
    if ($env:DSA_NEXT_TOOLS) { return $env:DSA_NEXT_TOOLS }
    return (Join-Path $env:LOCALAPPDATA 'DSA Next\tools')
}

function Expand-ZipPackage([string]$ZipPath, [string]$Destination) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    if (Test-Path -LiteralPath $Destination) { Remove-Item -LiteralPath $Destination -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $Destination | Out-Null
    [System.IO.Compression.ZipFile]::ExtractToDirectory($ZipPath, $Destination)
}

# WiX 5, its util/BAL extensions and the BootstrapperApplicationApi package are
# kept in a local tools folder (or downloaded once from NuGet). The setup-ui is
# compiled with MSBuild + .NET Framework 4.x WPF, so no .NET SDK is needed.
function Ensure-NuGetExtracted([string]$Id, [string]$PackageVersion, [string]$Destination, [string]$MarkerRel, [string]$ToolsRoot) {
    if (Test-Path -LiteralPath (Join-Path $Destination $MarkerRel)) { return }
    $downloads = Join-Path $ToolsRoot 'downloads'
    New-Item -ItemType Directory -Force -Path $downloads | Out-Null
    $lower = $Id.ToLowerInvariant()
    $file = Join-Path $downloads ("$lower.$PackageVersion.nupkg")
    if (-not (Test-Path -LiteralPath $file) -or ((Get-Item -LiteralPath $file).Length -eq 0)) {
        $url = "https://api.nuget.org/v3-flatcontainer/$lower/$PackageVersion/$lower.$PackageVersion.nupkg"
        Write-Host "Downloading $Id $PackageVersion..."
        $curl = Get-Command curl.exe -ErrorAction SilentlyContinue
        if ($curl) {
            & $curl.Source -L --fail --retry 5 --retry-delay 2 --connect-timeout 20 --max-time 900 -o $file $url
            if ($LASTEXITCODE -ne 0) { throw "Downloading $Id failed." }
        } else {
            Invoke-WebRequest -Uri $url -OutFile $file
        }
    }
    Expand-ZipPackage $file $Destination
}

function Resolve-WixRuntime([string]$ToolsRoot) {
    if ($env:DOTNET_ROOT -and (Test-Path -LiteralPath (Join-Path $env:DOTNET_ROOT 'host\fxr'))) {
        return $env:DOTNET_ROOT
    }
    $dotnetCmd = Get-Command dotnet.exe -ErrorAction SilentlyContinue
    if ($dotnetCmd) {
        $runtimes = & $dotnetCmd.Source --list-runtimes 2>$null
        if ($runtimes -match 'Microsoft\.NETCore\.App\s+([6-9])\.') { return '' }
    }
    $cached = Join-Path $ToolsRoot 'dotnet'
    if (Test-Path -LiteralPath (Join-Path $cached 'host\fxr')) { return $cached }
    # Build a private runtime from an installed DSA's self-contained .NET 8 files.
    $installed = Join-Path $env:ProgramFiles 'DSA\settings'
    $hostfxr = Join-Path $installed 'hostfxr.dll'
    $deps = Join-Path $installed 'DsaSettings.deps.json'
    if ((Test-Path -LiteralPath $hostfxr) -and (Test-Path -LiteralPath $deps)) {
        Write-Host 'Preparing a private .NET runtime for WiX from installed DSA runtime files...'
        $fxVer = '8.0.34'
        $fx = Join-Path $cached "host\fxr\$fxVer"
        $shared = Join-Path $cached "shared\Microsoft.NETCore.App\$fxVer"
        New-Item -ItemType Directory -Force -Path $fx, $shared | Out-Null
        Copy-Item -LiteralPath $hostfxr -Destination (Join-Path $fx 'hostfxr.dll') -Force
        Copy-Item -Path (Join-Path $installed '*.dll') -Destination $shared -Force
        $depsJson = Get-Content -Raw -LiteralPath $deps | ConvertFrom-Json
        $target = $depsJson.targets.'.NETCoreApp,Version=v8.0/win-x64'
        $runtimePack = $null
        foreach ($prop in $target.PSObject.Properties) {
            if ($prop.Name -like 'runtimepack.Microsoft.NETCore.App.Runtime.win-x64/*') { $runtimePack = $prop.Value; break }
        }
        if (-not $runtimePack) { throw 'Installed DSA runtime metadata has no .NET runtime pack.' }
        $runtimeFiles = @{}
        if ($runtimePack.runtime) {
            foreach ($p in $runtimePack.runtime.PSObject.Properties) { $runtimeFiles[$p.Name] = @{} }
        }
        $nativeFiles = @{}
        if ($runtimePack.native) {
            foreach ($p in $runtimePack.native.PSObject.Properties) { $nativeFiles[$p.Name] = @{} }
        }
        $runtimeDeps = [ordered]@{
            runtimeTarget = [ordered]@{ name = '.NETCoreApp,Version=v8.0'; signature = '' }
            compilationOptions = @{}
            targets = [ordered]@{
                '.NETCoreApp,Version=v8.0' = [ordered]@{
                    "Microsoft.NETCore.App/$fxVer" = [ordered]@{ runtime = $runtimeFiles; native = $nativeFiles }
                }
            }
            libraries = [ordered]@{
                "Microsoft.NETCore.App/$fxVer" = [ordered]@{ type = 'package'; serviceable = $true; sha512 = '' }
            }
        }
        Write-Utf8NoBom (Join-Path $shared 'Microsoft.NETCore.App.deps.json') (($runtimeDeps | ConvertTo-Json -Depth 12) + "`n")
        Write-Utf8NoBom (Join-Path $shared '.version') "$fxVer`n"
        return $cached
    }
    throw 'WiX needs a .NET 6+ runtime (Microsoft.NETCore.App). Install the .NET Runtime or set DOTNET_ROOT.'
}

function Find-MSBuild {
    $cmd = Get-Command msbuild.exe -ErrorAction SilentlyContinue
    if ($cmd -and $cmd.Source) { return $cmd.Source }
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path -LiteralPath $vswhere) {
        $found = & $vswhere -latest -products * -requires Microsoft.Component.MSBuild -find 'MSBuild\**\Bin\MSBuild.exe' 2>$null
        foreach ($p in $found) {
            if ($p -and (Test-Path -LiteralPath $p)) { return $p }
        }
    }
    foreach ($candidate in @(
        (Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\2022\BuildTools\MSBuild\Current\Bin\MSBuild.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\2022\Community\MSBuild\Current\Bin\MSBuild.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\2022\Professional\MSBuild\Current\Bin\MSBuild.exe'),
        (Join-Path $env:ProgramFiles 'Microsoft Visual Studio\2022\BuildTools\MSBuild\Current\Bin\MSBuild.exe')
    )) {
        if (Test-Path -LiteralPath $candidate) { return $candidate }
    }
    return $null
}

function Build-DsaSetupUi([string]$Version, [string]$ToolsRoot, [string]$InstallerBuildRoot, [string]$IconExeIco, [string]$SignBat) {
    $msbuild = Find-MSBuild
    if (-not $msbuild) { throw 'MSBuild was not found; install Visual Studio Build Tools.' }
    $installerDir = Join-Path $root 'src\host\platform\windows\installer'
    $setupUiSrc = Join-Path $installerDir 'setup-ui'
    $sharedSetupSrc = Join-Path $root 'dsx\setup\window.mingw'
    $userFolders = Join-Path $root 'src\host\platform\windows\settings\DsaSettings.Core\UserFolders.cs'
    $baaDll = Join-Path $ToolsRoot 'ext-baa\lib\net462\WixToolset.BootstrapperApplicationApi.dll'
    $mbaNative = Join-Path $ToolsRoot 'ext-baa\runtimes\win-x64\native\mbanative.dll'
    foreach ($req in @($baaDll, $mbaNative, (Join-Path $setupUiSrc 'FoldersPage.xaml'), (Join-Path $sharedSetupSrc 'MainWindow.xaml'), $userFolders)) {
        if (-not (Test-Path -LiteralPath $req)) { throw "setup-ui input missing: $req" }
    }
    $projDir = Join-Path $InstallerBuildRoot 'setup-ui-build'
    $outDir = Join-Path $InstallerBuildRoot 'setup-ui'
    if (Test-Path -LiteralPath $outDir) { Remove-Item -LiteralPath $outDir -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $projDir, $outDir | Out-Null
    $parts = @($Version.Split('.'))
    while ($parts.Count -lt 4) { $parts += '0' }
    $fileVer = ($parts[0..3] -join '.')
    $assemblyInfo = @"
using System.Reflection;
[assembly: AssemblyTitle("DSA Next Setup")]
[assembly: AssemblyDescription("DSA Next Setup")]
[assembly: AssemblyCompany("DSA Next")]
[assembly: AssemblyProduct("DSA Next")]
[assembly: AssemblyCopyright("Copyright ThisIsThePy and DSA Next contributors. Licensed under the Apache License 2.0.")]
[assembly: AssemblyVersion("$fileVer")]
[assembly: AssemblyFileVersion("$fileVer")]
[assembly: AssemblyInformationalVersion("$Version")]
"@
    Write-Utf8NoBom (Join-Path $projDir 'AssemblyInfo.cs') $assemblyInfo
    $frameworkDir = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319'
    $proj = @"
<Project ToolsVersion="15.0" xmlns="http://schemas.microsoft.com/developer/msbuild/2003">
  <PropertyGroup>
    <Configuration>Release</Configuration>
    <Platform>x64</Platform>
    <OutputType>WinExe</OutputType>
    <AssemblyName>DsaSetup</AssemblyName>
    <RootNamespace>Dsa.Setup</RootNamespace>
    <TargetFrameworkVersion>v4.7.2</TargetFrameworkVersion>
    <FrameworkPathOverride>$frameworkDir</FrameworkPathOverride>
    <OutputPath>$outDir\</OutputPath>
    <IntermediateOutputPath>$projDir\obj\</IntermediateOutputPath>
    <ApplicationManifest>$(Join-Path $setupUiSrc 'app.manifest')</ApplicationManifest>
    <ApplicationIcon>$IconExeIco</ApplicationIcon>
    <LangVersion>latest</LangVersion>
    <PlatformTarget>x64</PlatformTarget>
    <DebugType>none</DebugType>
    <Optimize>true</Optimize>
    <TreatWarningsAsErrors>false</TreatWarningsAsErrors>
    <GenerateAssemblyInfo>false</GenerateAssemblyInfo>
    <AutoGenerateBindingRedirects>false</AutoGenerateBindingRedirects>
    <Utf8Output>true</Utf8Output>
  </PropertyGroup>
  <ItemGroup>
    <Reference Include="System" />
    <Reference Include="System.Core" />
    <Reference Include="System.Xaml" />
    <Reference Include="System.Management" />
    <Reference Include="WindowsBase" />
    <Reference Include="PresentationCore" />
    <Reference Include="PresentationFramework" />
    <Reference Include="WixToolset.BootstrapperApplicationApi"><HintPath>$baaDll</HintPath></Reference>
  </ItemGroup>
  <ItemGroup>
    <Compile Include="$setupUiSrc\*.cs" />
    <Compile Include="$sharedSetupSrc\*.cs" />
    <Compile Include="$userFolders" />
    <Compile Include="$projDir\AssemblyInfo.cs" />
    <Page Include="$sharedSetupSrc\MainWindow.xaml"><Generator>MSBuild:Compile</Generator><SubType>Designer</SubType></Page>
    <Page Include="$sharedSetupSrc\Styles.xaml"><Generator>MSBuild:Compile</Generator><SubType>Designer</SubType></Page>
    <Page Include="$setupUiSrc\FoldersPage.xaml"><Generator>MSBuild:Compile</Generator><SubType>Designer</SubType></Page>
    <Resource Include="$(Join-Path $root 'assets\icon-exe.png')" Link="assets\logo.png" />
    <Resource Include="$IconExeIco" Link="assets\logo.ico" />
  </ItemGroup>
  <Import Project="`$(MSBuildToolsPath)\Microsoft.CSharp.targets" />
</Project>
"@
    $projPath = Join-Path $projDir 'DsaSetup.csproj'
    Write-Utf8NoBom $projPath $proj
    & $msbuild $projPath /nologo /v:minimal /t:Rebuild /p:Configuration=Release /p:Platform=x64 2>&1 | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "setup-ui build failed with exit code $LASTEXITCODE" }
    $exe = Join-Path $outDir 'DsaSetup.exe'
    if (-not (Test-Path -LiteralPath $exe)) { throw "setup-ui build produced no $exe" }
    Copy-Item -LiteralPath $mbaNative -Destination (Join-Path $outDir 'mbanative.dll') -Force
    Copy-Item -LiteralPath $baaDll -Destination (Join-Path $outDir 'WixToolset.BootstrapperApplicationApi.dll') -Force
    Copy-Item -LiteralPath (Join-Path $setupUiSrc 'App.config') -Destination (Join-Path $outDir 'DsaSetup.exe.config') -Force
    if ($SignBat -and (Test-Path -LiteralPath $SignBat)) {
        Write-Host 'Signing DsaSetup.exe...'
        & $SignBat $exe 2>&1 | Out-Host
        if ($LASTEXITCODE -ne 0) { throw "Signing failed: $exe" }
    }
    return $outDir
}

# patch_exe.py needs PyInstaller's version-info writer plus pywin32. Prefer a
# Python that has them (DSA_PATCH_PYTHON, an existing project venv, repo venv,
# then python on PATH); otherwise version metadata would be silently skipped.
function Find-PatchPython {
    $candidates = @()
    if ($env:DSA_PATCH_PYTHON) { $candidates += $env:DSA_PATCH_PYTHON }
    $candidates += 'D:\myproject\wsa_installer_download\venv\Scripts\python.exe'
    $candidates += (Join-Path $root '.venv\Scripts\python.exe')
    $cmd = Get-Command python -ErrorAction SilentlyContinue
    if ($cmd -and $cmd.Source) { $candidates += $cmd.Source }
    foreach ($candidate in $candidates) {
        if (-not $candidate -or -not (Test-Path -LiteralPath $candidate)) { continue }
        $prevEap = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        & $candidate -c "import PyInstaller, win32api" 2>$null | Out-Null
        $probeExit = $LASTEXITCODE
        $ErrorActionPreference = $prevEap
        if ($probeExit -eq 0) { return $candidate }
    }
    return $null
}

function Quote-ProcessArg([string]$Arg) {
    if ($Arg -match '[\s"]') {
        return '"' + ($Arg -replace '"', '\"') + '"'
    }
    return $Arg
}

$vcvars = Find-VsDevCmd
if (-not $vcvars) {
    throw 'Visual Studio 2022 (or Build Tools) with the C++ x64 workload was not found.'
}
Write-Host "MSVC environment: $vcvars"

$envLines = & cmd.exe /c "`"$vcvars`" >nul 2>nul && set"
foreach ($line in $envLines) {
    $eq = $line.IndexOf('=')
    if ($eq -gt 0) {
        Set-Item -Path "Env:$($line.Substring(0, $eq))" -Value $line.Substring($eq + 1)
    }
}

$sdkLibRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Lib'
$sdkIncRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Include'
$sdk = $null
if (Test-Path $sdkLibRoot) {
    $sdk = Get-ChildItem $sdkLibRoot -Directory |
        Sort-Object Name -Descending |
        Where-Object { Test-Path (Join-Path $_.FullName 'um\x64\kernel32.lib') } |
        Select-Object -First 1
}
if (-not $sdk) { throw 'No Windows 10/11 SDK with x64 libraries was found.' }
$ver = $sdk.Name
$sdkLib = "$sdkLibRoot\$ver\um\x64;$sdkLibRoot\$ver\ucrt\x64"
$sdkInc = "$sdkIncRoot\$ver\um;$sdkIncRoot\$ver\ucrt;$sdkIncRoot\$ver\shared"
if ($env:LIB) { $sdkLib = "$sdkLib;$env:LIB" }
if ($env:INCLUDE) { $sdkInc = "$sdkInc;$env:INCLUDE" }
$env:LIB = $sdkLib
$env:INCLUDE = $sdkInc
Write-Host "Windows SDK: $ver"

$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if ((Test-Path $cargoBin) -and ($env:Path -notlike "*$cargoBin*")) {
    $env:Path = "$cargoBin;$env:Path"
}

# --- Shared runtime artwork: icon.ico + NSIS branding bitmaps ----------------
$iconPng = Join-Path $root 'assets\icon.png'
$iconIco = Join-Path $root 'assets\icon.ico'
$iconExePng = Join-Path $root 'assets\icon-exe.png'
$iconExeIco = Join-Path $root 'assets\icon-exe.ico'
if (-not (Test-Path -LiteralPath $iconIco) -and (Test-Path -LiteralPath $iconPng)) {
    Write-Host 'Generating assets\icon.ico from assets\icon.png...'
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'make-ico.ps1') -Source $iconPng -Output $iconIco
    if ($LASTEXITCODE -ne 0) { throw 'Generating assets\icon.ico failed.' }
}
if (-not (Test-Path -LiteralPath $iconExeIco) -and (Test-Path -LiteralPath $iconExePng)) {
    Write-Host 'Generating assets\icon-exe.ico from assets\icon-exe.png...'
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'make-ico.ps1') -Source $iconExePng -Output $iconExeIco
    if ($LASTEXITCODE -ne 0) { throw 'Generating assets\icon-exe.ico failed.' }
}
$tempRoot = Join-Path $env:TEMP 'dsa-next-build'
# Reuse one cached target dir so repeat full builds are incremental (no full
# recompilation), instead of duplicating gigabytes under %TEMP% each run.
if ($env:DSA_BUILD_TARGET) {
    $targetDir = $env:DSA_BUILD_TARGET
} else {
    $targetDir = Join-Path $env:LOCALAPPDATA 'DSA Next\build-target'
}
New-Item -ItemType Directory -Force -Path $tempRoot, $targetDir | Out-Null
$env:CARGO_TARGET_DIR = $targetDir
$profile = if ($DebugBuild) { 'debug' } else { 'release' }
$offlineArg = if (-not $Online) { '--offline' } else { '' }

function Invoke-Cargo([string[]]$CargoArgs) {
    Write-Host "cargo $($CargoArgs -join ' ')"
    & cargo @CargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo failed with exit code $LASTEXITCODE" }
}

$hostManifest = Join-Path $root 'src\Cargo.toml'
$rootManifest = Join-Path $root 'Cargo.toml'

try {
    # The programs report this release's version, not their crates' own.
    $env:DSA_VERSION = $Version
    $env:DSA_NEXT_ICON = $iconExeIco

    # gfxstream's renderer is linked into dsa-gfx.exe from its static library,
    # when a local renderer build is present. Without it dsa-gfx still builds and
    # starts, saying it has no renderer.
    $gfxDir = ''
    if ($GfxstreamBackend) {
        $gfxDir = $GfxstreamBackend
    } else {
        foreach ($candidate in @(
            (Join-Path $root '.scratch\build-host-gfxstream\dist\lib'),
            (Join-Path $root 'dsx\hal\graphics\renderer\dist\lib')
        )) {
            if (Test-Path -LiteralPath (Join-Path $candidate 'dsx_gfx_backend.lib')) {
                $gfxDir = $candidate
                break
            }
        }
    }
    $hostFeatures = @()
    if ($gfxDir) {
        if (-not (Test-Path -LiteralPath (Join-Path $gfxDir 'dsx_gfx_backend.lib'))) {
            throw "-GfxstreamBackend $gfxDir holds no dsx_gfx_backend.lib"
        }
        $gfxDir = (Resolve-Path -LiteralPath $gfxDir).Path
        $env:DSX_GFX_BACKEND_DIR = $gfxDir
        $hostFeatures = @('--features', 'dsa-host-windows/gfxstream')
        Write-Host "gfxstream renderer: $gfxDir"
    } else {
        Write-Warning 'gfxstream renderer library not found; building dsa-gfx.exe without a renderer.'
    }

    $avbModulus = ($AvbKey -replace '^Modulus=', '').Trim()
    if ($avbModulus) {
        $env:DSA_AVB_PUBLIC_KEY = $avbModulus
    } else {
        Remove-Item Env:DSA_AVB_PUBLIC_KEY -ErrorAction SilentlyContinue
    }

    # 1) DSA Next UI bins from the root manifest.
    $uiArgs = @('build', '--manifest-path', $rootManifest, '--profile', $profile,
                '--bin', 'DsaSettings', '--bin', 'dsa-next-window')
    if ($offlineArg) { $uiArgs += $offlineArg }
    Invoke-Cargo $uiArgs

    # 2) Real upstream DSA host bins (with dsx\ shared core).
    $hostArgs = @('build', '--manifest-path', $hostManifest, '--profile', $profile) +
                $hostFeatures +
                @('-p', 'dsa-host-windows', '--bins')
    if ($offlineArg) { $hostArgs += $offlineArg }
    Invoke-Cargo $hostArgs

    # 3) The CLI (`dsa.exe`), the kernel process and its guests.
    $cliArgs = @('build', '--manifest-path', $hostManifest, '--profile', $profile,
                 '-p', 'dsa-cli', '--bin', 'dsa')
    if ($offlineArg) { $cliArgs += $offlineArg }
    Invoke-Cargo $cliArgs

    $kernelArgs = @('build', '--manifest-path', $hostManifest, '--profile', $profile,
                    '-p', 'dsa-host-kernel', '--bin', 'dsa-kernel', '--bin', 'dsa-notice')
    if ($offlineArg) { $kernelArgs += $offlineArg }
    Invoke-Cargo $kernelArgs

    # The host process of each of Android's processes carries its own C runtime.
    $processArgs = @('rustc', '--manifest-path', $hostManifest, '--profile', $profile,
                     '-p', 'dsa-host-kernel', '--bin', 'dsa-process')
    if ($offlineArg) { $processArgs += $offlineArg }
    $processArgs += @('--', '-C', 'target-feature=+crt-static')
    Invoke-Cargo $processArgs

    # What an app's processes are children of: no runtime, its own entry point.
    $appArgs = @('rustc', '--manifest-path', $hostManifest, '--profile', $profile,
                 '-p', 'dsa-host-group', '--bin', 'dsa-app')
    if ($offlineArg) { $appArgs += $offlineArg }
    $appArgs += @('--', '-C', 'panic=abort', '-C', 'opt-level=s',
                  '-C', 'link-arg=/ENTRY:start', '-C', 'link-arg=/NODEFAULTLIB',
                  '-C', 'link-arg=/SUBSYSTEM:WINDOWS')
    Invoke-Cargo $appArgs

    $outDir = Join-Path $targetDir $profile
    $distRoot = Join-Path $root 'dist'
    $dist = Join-Path $distRoot 'DSA Next'
    if (Test-Path -LiteralPath $dist) { Remove-Item -LiteralPath $dist -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $dist | Out-Null

    # 4) Single-directory layout: settings in settings\, everything else here.
    $settingsDir = Join-Path $dist 'settings'
    New-Item -ItemType Directory -Force -Path $settingsDir | Out-Null
    Copy-Item -LiteralPath (Join-Path $outDir 'DsaSettings.exe') -Destination (Join-Path $settingsDir 'DsaSettings.exe') -Force
    Copy-Item -LiteralPath (Join-Path $outDir 'dsa-next-window.exe') -Destination (Join-Path $dist 'dsa-next-window.exe') -Force

    $hostPrograms = @(
        'dsa-hostd.exe', 'dsa-wm.exe', 'dsa-tray.exe', 'dsa-gfx.exe',
        'dsa-app-window.exe', 'dsa-portable.exe',
        'dsa.exe', 'dsa-kernel.exe', 'dsa-process.exe', 'dsa-notice.exe', 'dsa-app.exe'
    )
    foreach ($name in $hostPrograms) {
        $src = Join-Path $outDir $name
        if (-not (Test-Path -LiteralPath $src)) { throw "Built program missing: $src" }
        Copy-Item -LiteralPath $src -Destination (Join-Path $dist $name) -Force
    }
    Copy-Item -LiteralPath $iconExeIco -Destination (Join-Path $dist 'dsa.ico') -Force

    # Shared runtime assets folder (never embedded in the EXEs).
    Copy-Item -LiteralPath (Join-Path $root 'assets') -Destination (Join-Path $dist 'assets') -Recurse -Force

    foreach ($folder in 'images', 'logs', 'settings', 'tmp', 'updates', 'kernel') {
        $dir = Join-Path $dist $folder
        if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
    }

    # Optional Android 17 kernel and first image payload.
    $kernelName = 'vmlinux'
    if ($Kernel) {
        if (-not (Test-Path -LiteralPath $Kernel)) { throw "Kernel not found: $Kernel" }
        Copy-Item -LiteralPath $Kernel -Destination (Join-Path $dist "kernel\$kernelName") -Force
    } else {
        Write-Warning "No -Kernel given: kernel\$kernelName is not staged (Android will not boot until it is placed there)."
    }

    $first = [ordered]@{ version = 'none'; android_major = 0; build = 0 }
    if ($ImageDir) {
        if (-not (Test-Path -LiteralPath (Join-Path $ImageDir 'image.json'))) {
            throw "-ImageDir $ImageDir has no image.json"
        }
        $imageJson = Get-Content -Raw -LiteralPath (Join-Path $ImageDir 'image.json') | ConvertFrom-Json
        if (-not $imageJson.version) { throw "-ImageDir $ImageDir image.json has no version" }
        $first = [ordered]@{
            version       = [string]$imageJson.version
            android_major = [int]$imageJson.android_major
            build         = [long]$imageJson.build
        }
        $imageDest = Join-Path $dist ("images\images\" + $first.version)
        New-Item -ItemType Directory -Force -Path $imageDest | Out-Null
        $imageFiles = @('image.json', 'system.vhdx', 'initrd.img', 'apps.zip',
                        'NOTICE.html.gz', 'NOTICE.xml.gz', 'NOTICE.txt')
        foreach ($file in $imageFiles) {
            $src = Join-Path $ImageDir $file
            if (Test-Path -LiteralPath $src) {
                Copy-Item -LiteralPath $src -Destination (Join-Path $imageDest $file) -Force
            }
        }
    }

    $update = $null
    if ($ListUrl) {
        if ($TrustedKey.Count -eq 0) { throw '-ListUrl needs at least one -TrustedKey' }
        $update = [ordered]@{
            list_url     = $ListUrl
            trusted_keys = @($TrustedKey)
        }
        if ($ProgramListUrl) {
            if (-not $ListUrl) { throw '-ProgramListUrl needs -ListUrl and -TrustedKey' }
            $update.program_list_url = $ProgramListUrl
            $update.program_dir = '{data}\updates'
        }
        if ($PrereleaseProgramListUrl) {
            if (-not $ProgramListUrl) { throw '-PrereleaseProgramListUrl needs -ProgramListUrl' }
            $update.prerelease_program_list_url = $PrereleaseProgramListUrl
        }
        if ($Channel) {
            if (-not $ProgramListUrl) { throw '-Channel needs -ProgramListUrl' }
            $update.channel = $Channel
        }
    }

    $installedKernel = [ordered]@{
        program = '{program}\dsa-kernel.exe'
        kernel  = "{program}\kernel\$kernelName"
    }
    $config = [ordered]@{
        kernel         = $installedKernel.kernel
        kernel_process = [ordered]@{ program = $installedKernel.program }
        images_dir     = '{data}\images'
        first_image    = $first
        log_file       = '{data}\logs\dsa-hostd.log'
        settings_dir   = '{data}\settings'
    }
    if ($update) { $config.update = $update }
    $configText = ($config | ConvertTo-Json -Depth 8) + "`n"
    Write-Utf8NoBom (Join-Path $dist 'dsa-hostd.json') $configText

    $package = [ordered]@{
        first_image    = $first
        kernel_process = $installedKernel
    }
    if ($update) { $package.update = $update }
    $packageText = ($package | ConvertTo-Json -Depth 8) + "`n"
    Write-Utf8NoBom (Join-Path $dist 'installed-package.json') $packageText

    # JSON-driven single install/download directory (never ProgramData).
    $state = [ordered]@{ InstallDir = $InstallDir; DownloadDir = $InstallDir }
    $stateText = ($state | ConvertTo-Json) + "`n"
    Write-Utf8NoBom (Join-Path $dist 'dsa-next-state.json') $stateText

    # 5) Patch version info into every EXE and sign every EXE with DSA Next's key.
    $verInfo = Join-Path $root 'file_version_info.txt'
    $patchPy = Join-Path $PSScriptRoot 'patch_exe.py'
    $pyPatch = Find-PatchPython
    $exes = @(Get-ChildItem -LiteralPath $dist -Filter '*.exe' -Recurse -File)
    $verTemplate = if (Test-Path -LiteralPath $verInfo) { Get-Content -LiteralPath $verInfo -Raw } else { '' }
    if ($verTemplate -and $pyPatch) {
        foreach ($f in $exes) {
            $spec = Join-Path $tempRoot ("version-" + $f.BaseName + ".txt")
            $text = $verTemplate -replace "StringStruct\('OriginalFilename', '[^']*'\)", "StringStruct('OriginalFilename', '$($f.Name)')"
            Write-Utf8NoBom $spec $text
            if ($f.Name -ieq '7z.exe') {
                # 7-Zip was not built with DSA Next's resources: swap its icon too.
                & $pyPatch $patchPy $f.FullName --version $spec --ico $iconExeIco --no-strings
            } else {
                & $pyPatch $patchPy $f.FullName --version $spec --no-icon --no-strings
            }
            if ($LASTEXITCODE -ne 0) { throw "Version info patch failed: $($f.FullName)" }
            if ((Get-Item -LiteralPath $f.FullName).VersionInfo.ProductName -ne 'DSA Next') {
                throw "Version info was not written: $($f.FullName)"
            }
        }
    } elseif (-not $verTemplate) {
        throw "Version info spec not found: $verInfo"
    } else {
        throw 'No Python with PyInstaller + pywin32 found for version info (set DSA_PATCH_PYTHON).'
    }

    $signBat = Join-Path $PSScriptRoot 'sign-exe.bat'
    if (-not (Test-Path -LiteralPath $signBat)) { throw "Signer not found: $signBat" }
    foreach ($f in $exes) {
        Write-Host "Signing $($f.Name)..."
        & $signBat $f.FullName
        if ($LASTEXITCODE -ne 0) { throw "Signing failed: $($f.FullName)" }
    }

    # 6) Original DSA setup flow: WiX MSI + Burn setup.exe carrying setup-ui.
    $setupExe = Join-Path $distRoot 'DSA Next Setup.exe'
    if (-not $SkipSetup) {
        if (Test-Path -LiteralPath $setupExe) { Remove-Item -LiteralPath $setupExe -Force }
        $toolsRoot = Get-DsaToolsRoot
        Ensure-NuGetExtracted 'wix' '5.0.2' (Join-Path $toolsRoot 'wix') 'tools\net6.0\any\wix.exe' $toolsRoot
        Ensure-NuGetExtracted 'wixtoolset.util.wixext' '5.0.2' (Join-Path $toolsRoot 'ext-util') 'wixext5\WixToolset.Util.wixext.dll' $toolsRoot
        Ensure-NuGetExtracted 'wixtoolset.bal.wixext' '5.0.2' (Join-Path $toolsRoot 'ext-bal') 'wixext5\WixToolset.BootstrapperApplications.wixext.dll' $toolsRoot
        Ensure-NuGetExtracted 'wixtoolset.bootstrapperapplicationapi' '5.0.2' (Join-Path $toolsRoot 'ext-baa') 'lib\net462\WixToolset.BootstrapperApplicationApi.dll' $toolsRoot
        $wixExe = if ($env:DSA_WIX_EXE) { $env:DSA_WIX_EXE } else { Join-Path $toolsRoot 'wix\tools\net6.0\any\wix.exe' }
        if (-not (Test-Path -LiteralPath $wixExe)) { throw "wix.exe not found: $wixExe" }
        $wixRuntime = Resolve-WixRuntime $toolsRoot
        $prevDotnetRoot = $env:DOTNET_ROOT
        if ($wixRuntime) { $env:DOTNET_ROOT = $wixRuntime }
        try {
            $utilDll = Join-Path $toolsRoot 'ext-util\wixext5\WixToolset.Util.wixext.dll'
            $balDll = Join-Path $toolsRoot 'ext-bal\wixext5\WixToolset.BootstrapperApplications.wixext.dll'
            $installerBuildRoot = Join-Path $env:LOCALAPPDATA 'DSA Next\installer'
            New-Item -ItemType Directory -Force -Path $installerBuildRoot | Out-Null
            $installerDir = Join-Path $root 'src\host\platform\windows\installer'
            $setupUiDir = Build-DsaSetupUi -Version $Version -ToolsRoot $toolsRoot -InstallerBuildRoot $installerBuildRoot -IconExeIco $iconExeIco -SignBat $signBat

            $msiPath = Join-Path $installerBuildRoot 'dsa-next.msi'
            if (Test-Path -LiteralPath $msiPath) { Remove-Item -LiteralPath $msiPath -Force }
            $msiDefs = @(
                '-d', 'Arch=x64',
                '-d', "Version=$Version",
                '-d', 'ProductName=DSA Next',
                '-d', "SourceDir=$dist",
                '-d', "SettingsDir=$settingsDir"
            )
            if (Test-Path -LiteralPath (Join-Path $dist 'kernel\vmlinux')) {
                $msiDefs += @('-d', 'KernelPresent=1')
            }
            if ($ImageDir -and $first.version -ne 'none') {
                $stagedImage = Join-Path $dist ("images\images\" + $first.version)
                if (Test-Path -LiteralPath (Join-Path $stagedImage 'system.vhdx')) {
                    $msiDefs += @('-d', "ImageVersion=$($first.version)", '-d', "ImageDir=$stagedImage", '-d', 'ImageManifest=1')
                    if (Test-Path -LiteralPath (Join-Path $stagedImage 'apps.zip')) { $msiDefs += @('-d', 'ImageApps=1') }
                    foreach ($notice in @('NOTICE.html.gz', 'NOTICE.xml.gz', 'NOTICE.txt')) {
                        if (Test-Path -LiteralPath (Join-Path $stagedImage $notice)) { $msiDefs += @('-d', "ImageNotice=$notice"); break }
                    }
                }
            }
            Write-Host 'Building WiX MSI package...'
            & $wixExe build -arch x64 -ext $utilDll @msiDefs (Join-Path $installerDir 'dsa.wxs') -o $msiPath
            if ($LASTEXITCODE -ne 0) { throw "wix build (MSI) failed with exit code $LASTEXITCODE" }
            if (-not (Test-Path -LiteralPath $msiPath)) { throw "MSI was not created: $msiPath" }

            $bundleDefs = @(
                '-d', 'Arch=x64',
                '-d', "Version=$Version",
                '-d', 'ProductName=DSA Next',
                '-d', "MsiPath=$msiPath",
                '-d', "SetupUiDir=$setupUiDir",
                '-d', "SetupIcon=$iconExeIco"
            )
            if ($ImageDir -and $first.version -ne 'none' -and $first.android_major -gt 0) {
                $bundleDefs += @('-d', "AndroidMajor=$($first.android_major)")
            }
            $setupOut = Join-Path $installerBuildRoot 'DSA Next Setup.exe'
            if (Test-Path -LiteralPath $setupOut) { Remove-Item -LiteralPath $setupOut -Force }
            Write-Host 'Building setup.exe (WiX Burn bundle)...'
            & $wixExe build -arch x64 -ext $balDll -ext $utilDll @bundleDefs (Join-Path $installerDir 'bundle.wxs') -o $setupOut
            if ($LASTEXITCODE -ne 0) { throw "wix build (setup.exe) failed with exit code $LASTEXITCODE" }
            if (-not (Test-Path -LiteralPath $setupOut)) { throw "Setup was not created: $setupOut" }
            Copy-Item -LiteralPath $setupOut -Destination $setupExe -Force
        } finally {
            if ($prevDotnetRoot) { $env:DOTNET_ROOT = $prevDotnetRoot } else { Remove-Item Env:DOTNET_ROOT -ErrorAction SilentlyContinue }
        }
        Write-Host 'Signing DSA Next Setup.exe...'
        & $signBat $setupExe
        if ($LASTEXITCODE -ne 0) { throw "Signing failed: $setupExe" }
    }

    # 7) Install under the one directory C:\Program Files\DSA Next\ when requested.
    if ($Install) {
        $principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
        if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
            throw '-Install requires an elevated terminal (Run as Administrator).'
        }
        New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
        Copy-Item -Path (Join-Path $dist '*') -Destination $InstallDir -Recurse -Force
        $installedState = [ordered]@{ InstallDir = $InstallDir; DownloadDir = $InstallDir }
        Write-Utf8NoBom (Join-Path $InstallDir 'dsa-next-state.json') (($installedState | ConvertTo-Json) + "`n")
        & reg.exe add 'HKLM\SOFTWARE\thisisthepy\DSA' /v InstallFolder /t REG_SZ /d $InstallDir /f | Out-Null
        & reg.exe add 'HKLM\SOFTWARE\thisisthepy\DSA' /v DataFolder /t REG_SZ /d $InstallDir /f | Out-Null
        & reg.exe add 'HKLM\SOFTWARE\thisisthepy\DSA' /v Version /t REG_SZ /d $Version /f | Out-Null
        Write-Host "Installed to $InstallDir (no separate ProgramData used)."
    }

    Write-Host "Built dist\DSA Next\ with $($exes.Count) signed executables."
    if (Test-Path -LiteralPath $setupExe) {
        Write-Host "Installer: $setupExe"
    }
} finally {
    Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
    Remove-Item Env:DSA_VERSION -ErrorAction SilentlyContinue
    Remove-Item Env:DSA_NEXT_ICON -ErrorAction SilentlyContinue
    Remove-Item Env:DSX_GFX_BACKEND_DIR -ErrorAction SilentlyContinue
    Remove-Item Env:DSA_AVB_PUBLIC_KEY -ErrorAction SilentlyContinue
}
