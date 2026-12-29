@echo off
setlocal EnableExtensions EnableDelayedExpansion
cd /d "%~dp0"

rem ---------------------------------------------------------------------------
rem DSA Next - uitest.bat (local window UI test build)
rem
rem Builds src\ui\dsawindowui.rs through the root Cargo.toml bin "dsa-next-window"
rem into %LOCALAPPDATA%\DSA Next\build-target\release\dsa-next-window.exe,
rem optionally patches/signs it, and launches it. The installed DSA is not
rem modified and no administrator elevation is required.
rem
rem Usage:
rem   uitest.bat                 build, patch, sign and launch
rem   uitest.bat --no-launch     build only
rem
rem Environment knobs:
rem   DSA_NO_LAUNCH=1      build only, do not launch
rem   DSA_NO_PATCH=1       skip version patch
rem   DSA_NO_SIGN=1        skip Authenticode signing
rem   DSA_OFFLINE=0        allow cargo network (offline by default)
rem   CARGO_TARGET_DIR=... override the build output directory
rem   DSA_NO_PAUSE=1       do not pause on errors
rem ---------------------------------------------------------------------------

if /i "%~1"=="--no-launch" set "DSA_NO_LAUNCH=1"
if /i "%~1"=="--build-only" set "DSA_NO_LAUNCH=1"

set "SCRIPT=%~dp0src\ui\dsawindowui.rs"
if not exist "%SCRIPT%" (
    echo [uitest] Window UI source not found: %SCRIPT%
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
        echo [uitest] Visual Studio 2022 Build Tools not found - cargo cannot link.
        goto :fail
    )
    call "!VCVARS!" >nul 2>nul
    where link.exe >nul 2>nul
    if errorlevel 1 (
        echo [uitest] link.exe missing after loading: !VCVARS!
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
    echo [uitest] Windows 10/11 SDK not found - cargo cannot link.
    goto :fail
)
set "WindowsSdkDir=!KITSROOT!\"
set "WindowsSDKVersion=!SDKVER!\"
set "PATH=!KITSROOT!\bin\!SDKVER!\x64;!PATH!"
set "LIB=!KITSLIB!\!SDKVER!\um\x64;!KITSLIB!\!SDKVER!\ucrt\x64;!LIB!"
set "INCLUDE=!KITSROOT!\Include\!SDKVER!\um;!KITSROOT!\Include\!SDKVER!\ucrt;!KITSROOT!\Include\!SDKVER!\shared;!INCLUDE!"

rem --- offline by default so the cached test build never waits on network ----
if not "%DSA_OFFLINE%"=="0" set "CARGO_NET_OFFLINE=true"

rem --- build output: shared cached target dir + temp runtime state -----------
if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=%LOCALAPPDATA%\DSA Next\build-target"
set "OUT=!CARGO_TARGET_DIR!\release\dsa-next-window.exe"
if not defined DSA_NEXT_ASSETS set "DSA_NEXT_ASSETS=%~dp0assets"
if not defined DSA_NEXT_HOME set "DSA_NEXT_HOME=%TEMP%\DSA Next Window Test"
if not exist "%DSA_NEXT_HOME%" mkdir "%DSA_NEXT_HOME%" >nul 2>&1
set "DSA_NEXT_STATE_DIR=%DSA_NEXT_HOME%"
powershell -NoProfile -Command "$p=$env:DSA_NEXT_STATE_DIR; $j=@{InstallDir=$p;DownloadDir=$p} | ConvertTo-Json -Compress; [IO.File]::WriteAllText((Join-Path $p 'dsa-next-state.json'), $j, (New-Object Text.UTF8Encoding($false)))"

rem --- close the previous test preview so the exe can be replaced -----------
tasklist /FI "IMAGENAME eq dsa-next-window.exe" 2>nul | find /I "dsa-next-window.exe" >nul
if not errorlevel 1 (
    echo [uitest] Closing running dsa-next-window.exe...
    taskkill /F /IM dsa-next-window.exe >nul 2>&1
    ping -n 2 127.0.0.1 >nul
)

echo [uitest] Building src\ui\dsawindowui.rs: Cargo.toml, bin dsa-next-window, release...
cargo build --release --manifest-path "%~dp0Cargo.toml" --bin dsa-next-window
if errorlevel 1 (
    echo [uitest] Build failed.
    goto :fail
)
if not exist "!OUT!" (
    echo [uitest] Built executable not found: !OUT!
    goto :fail
)
echo [uitest] Built: !OUT!

rem --- patch version info ----------------------------------------------------
set "PATCH_BAT=%~dp0scripts\patch-exe.bat"
if not "%DSA_NO_PATCH%"=="1" if exist "%PATCH_BAT%" (
    echo [uitest] Patching !OUT!...
    call "%PATCH_BAT%" "!OUT!" --version "%~dp0file_version_info.txt" --no-icon --no-strings
    if errorlevel 1 echo [uitest] [WARN] Patch failed - continuing with the unpatched exe.
)

rem --- Authenticode sign with the local certificate --------------------------
set "SIGN_BAT=%~dp0scripts\sign-exe.bat"
if not "%DSA_NO_SIGN%"=="1" if exist "%SIGN_BAT%" (
    echo [uitest] Signing !OUT!...
    call "%SIGN_BAT%" "!OUT!"
    if errorlevel 1 echo [uitest] [WARN] Signing failed - continuing unsigned.
)

if not "%DSA_NO_LAUNCH%"=="1" (
    echo [uitest] Launching !OUT! --running ...
    start "" "!OUT!" --running
)

endlocal
exit /b 0

:fail
if not "%DSA_NO_PAUSE%"=="1" pause
endlocal
exit /b 1
