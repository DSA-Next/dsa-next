@echo off
setlocal EnableExtensions EnableDelayedExpansion
cd /d "%~dp0"

rem ---------------------------------------------------------------------------
rem DSA Next - settings_uitest.bat (fast UI-only build for DsaSettings)
rem
rem Builds ONLY the settings UI binary (src\ui\dsasettingui.rs -> DsaSettings.exe)
rem in an incremental debug target so UI edits rebuild quickly. The executable
rem is copied to a temp folder and launched there with DSA_NEXT_TEST=1, so it
rem never touches the installed DSA Next folder, never needs administrator
rem elevation, and never locks the build output.
rem
rem Usage:
rem   settings_uitest.bat                  build + launch the UI preview
rem   settings_uitest.bat --no-launch      build only
rem   settings_uitest.bat --page memory    forward launch arguments
rem
rem Environment knobs:
rem   DSA_NO_LAUNCH=1       build only, do not launch
rem   DSA_UI_PROFILE=debug  "debug" (default, fastest incremental) or "release"
rem   DSA_OFFLINE=0         allow cargo network (offline by default)
rem   DSA_NO_PAUSE=1        do not pause on errors
rem ---------------------------------------------------------------------------

set "NO_LAUNCH=%DSA_NO_LAUNCH%"
set "LAUNCH_ARGS="
if /i "%~1"=="--no-launch" (
    set "NO_LAUNCH=1"
) else (
    set "LAUNCH_ARGS=%*"
)

if not defined DSA_UI_PROFILE set "DSA_UI_PROFILE=debug"
if not defined DSA_NEXT_ASSETS set "DSA_NEXT_ASSETS=%~dp0assets"
if not defined DSA_NEXT_ICON if exist "%~dp0assets\icon-exe.ico" set "DSA_NEXT_ICON=%~dp0assets\icon-exe.ico"
set "SRC=%~dp0src\ui\dsasettingui.rs"
if not exist "%SRC%" (
    echo [settings_uitest] UI source not found: %SRC%
    goto :fail
)

set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "KITSROOT=%ProgramFiles(x86)%\Windows Kits\10"
set "KITSLIB=%ProgramFiles(x86)%\Windows Kits\10\Lib"

rem --- MSVC environment (link.exe) -------------------------------------------
if not defined VCToolsInstallDir (
    set "VCVARS="
    if exist "!VSWHERE!" (
        for /f "usebackq delims=" %%P in (`"!VSWHERE!" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do (
            if exist "%%P\VC\Auxiliary\Build\vcvars64.bat" set "VCVARS=%%P\VC\Auxiliary\Build\vcvars64.bat"
        )
    )
    if not defined VCVARS for %%E in (BuildTools Community Professional Enterprise) do (
        if exist "!ProgramFiles(x86)!\Microsoft Visual Studio\2022\%%E\VC\Auxiliary\Build\vcvars64.bat" set "VCVARS=!ProgramFiles(x86)!\Microsoft Visual Studio\2022\%%E\VC\Auxiliary\Build\vcvars64.bat"
        if exist "!ProgramFiles!\Microsoft Visual Studio\2022\%%E\VC\Auxiliary\Build\vcvars64.bat" set "VCVARS=!ProgramFiles!\Microsoft Visual Studio\2022\%%E\VC\Auxiliary\Build\vcvars64.bat"
    )
    if not defined VCVARS (
        echo [settings_uitest] Visual Studio 2022 Build Tools not found - cargo cannot link.
        goto :fail
    )
    call "!VCVARS!" >nul 2>nul
    where link.exe >nul 2>nul
    if errorlevel 1 (
        echo [settings_uitest] link.exe missing after loading: !VCVARS!
        goto :fail
    )
)

rem --- Windows SDK lib/include/rc.exe ----------------------------------------
set "SDKVER="
if exist "!KITSLIB!" (
    for /f "delims=" %%V in ('dir /b /o-n "!KITSLIB!" 2^>nul') do (
        if not defined SDKVER if exist "!KITSLIB!\%%V\um\x64\kernel32.lib" if exist "!KITSROOT!\bin\%%V\x64\rc.exe" set "SDKVER=%%V"
    )
)
if not defined SDKVER if exist "!KITSLIB!" (
    for /f "delims=" %%V in ('dir /b /o-n "!KITSLIB!" 2^>nul') do (
        if not defined SDKVER if exist "!KITSLIB!\%%V\um\x64\kernel32.lib" set "SDKVER=%%V"
    )
)
if not defined SDKVER (
    echo [settings_uitest] Windows 10/11 SDK not found - cargo cannot link.
    goto :fail
)
set "WindowsSdkDir=!KITSROOT!\"
set "WindowsSDKVersion=!SDKVER!\"
set "PATH=!KITSROOT!\bin\!SDKVER!\x64;!PATH!"
set "LIB=!KITSLIB!\!SDKVER!\um\x64;!KITSLIB!\!SDKVER!\ucrt\x64;!LIB!"
set "INCLUDE=!KITSROOT!\Include\!SDKVER!\um;!KITSROOT!\Include\!SDKVER!\ucrt;!KITSROOT!\Include\!SDKVER!\shared;!INCLUDE!"

if not "%DSA_OFFLINE%"=="0" set "CARGO_NET_OFFLINE=true"

rem --- fast incremental UI target (separate from the full product build) -----
if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=%LOCALAPPDATA%\DSA Next\ui-test-target"
if /i "%DSA_UI_PROFILE%"=="release" (
    set "PROFILE_ARGS=--release"
    set "PROFILE_DIR=release"
) else (
    set "PROFILE_ARGS="
    set "PROFILE_DIR=debug"
)
set "BUILT=!CARGO_TARGET_DIR!\!PROFILE_DIR!\DsaSettings.exe"

echo [settings_uitest] Building DsaSettings UI (%PROFILE_DIR%, incremental)...
cargo build %PROFILE_ARGS% --manifest-path "%~dp0Cargo.toml" --bin DsaSettings
if errorlevel 1 (
    echo [settings_uitest] Build failed.
    goto :fail
)
if not exist "!BUILT!" (
    echo [settings_uitest] Built executable not found: !BUILT!
    goto :fail
)

rem --- stage and launch from temp so the build output is never locked --------
set "RUN_DIR=%TEMP%\DSA Next Settings UI"
if not exist "!RUN_DIR!" mkdir "!RUN_DIR!" >nul 2>&1
set "RUN_EXE=!RUN_DIR!\DsaSettings.exe"
powershell -NoProfile -Command "Get-Process DsaSettings -ErrorAction SilentlyContinue | Where-Object { $_.Path -ieq $env:RUN_EXE } | Stop-Process -Force -ErrorAction SilentlyContinue"
copy /Y "!BUILT!" "!RUN_EXE!" >nul
if errorlevel 1 (
    echo [settings_uitest] Could not copy EXE to !RUN_EXE!
    goto :fail
)
set "DSA_NEXT_HOME=!RUN_DIR!"
powershell -NoProfile -Command "$p=$env:RUN_DIR; $j=@{InstallDir=$p;DownloadDir=$p} | ConvertTo-Json -Compress; [IO.File]::WriteAllText((Join-Path $p 'dsa-next-state.json'), $j, (New-Object Text.UTF8Encoding($false)))"
echo [settings_uitest] Built !PROFILE_DIR! UI: !BUILT!
echo [settings_uitest] Preview exe: !RUN_EXE!

if not "%NO_LAUNCH%"=="1" (
    echo [settings_uitest] Launching UI preview with DSA_NEXT_TEST=1 !LAUNCH_ARGS!
    set "DSA_UI_ARGS=!LAUNCH_ARGS!"
    powershell -NoProfile -Command "$env:DSA_NEXT_TEST='1'; if ($env:DSA_UI_ARGS) { Start-Process -FilePath $env:RUN_EXE -ArgumentList $env:DSA_UI_ARGS } else { Start-Process -FilePath $env:RUN_EXE }"
) else (
    echo [settings_uitest] Build only: not launching.
)

endlocal
exit /b 0

:fail
if not "%DSA_NO_PAUSE%"=="1" pause
endlocal
exit /b 1
