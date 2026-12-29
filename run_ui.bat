@echo off
setlocal EnableExtensions EnableDelayedExpansion
cd /d "%~dp0"

rem ---------------------------------------------------------------------------
rem DSA Next - run_ui.bat (Android app window / window tab UI)
rem
rem Normal mode builds the REAL DSA app window host from the upstream DSA
rem workspace (src\Cargo.toml, -p dsa-host-windows --bin dsa-app-window). Its
rem caption/UI is DSA Next's Hive title bar with macOS traffic lights, drawn
rem straight into DSA's compositor so Android frames and input stay intact.
rem No separate client EXE is built or installed.
rem
rem   run_ui.bat            build + patch + sign + replace installed
rem                         C:\Program Files\DSA Next\dsa-app-window.exe + restart DsaHost
rem   run_ui.bat --test     incremental cached build of src\ui\dsawindowui.rs
rem                         -> build + run from a temp folder
rem                         (installed DSA and its state are untouched)
rem
rem Source analysis (src\host\platform\windows\src):
rem   dsa-app-window.exe is the app window host template
rem   (app_programs\window.rs: TEMPLATE_NAME = "dsa-app-window.exe"). The DSA
rem   service hard-links it as apps\<user>\<package>\<App>.exe to create each
rem   separate Android app window; it owns those windows and shows their frames.
rem   dsa-wm.exe is the compositor and dsa-gfx.exe is the renderer.
rem
rem Environment knobs:
rem   DSA_NO_REPLACE=1     do not replace installed dsa-app-window.exe
rem   DSA_NO_LAUNCH=1      build/patch/sign/replace only, do not launch
rem   DSA_NO_PATCH=1       skip version patch
rem   DSA_NO_SIGN=1        skip Authenticode signing
rem   DSA_NO_RESTART=1     do not restart the DsaHost service after replacing
rem   DSA_OFFLINE=1        force cargo offline
rem   DSA_INSTALL=...      override installed DSA folder
rem   CARGO_TARGET_DIR=... override the build output directory
rem ---------------------------------------------------------------------------

set "TEST=0"
if /i "%~1"=="--test" set "TEST=1"
if /i "%~1"=="-test" set "TEST=1"
if /i "%~1"=="--demo" set "TEST=1"
if /i "%~1"=="-noreplace" set "DSA_NO_REPLACE=1"
if "%TEST%"=="1" set "DSA_NO_REPLACE=1"
if not defined DSA_INSTALL set "DSA_INSTALL=C:\Program Files\DSA Next"
if not defined DSA_NEXT_ASSETS set "DSA_NEXT_ASSETS=%~dp0assets"
if not defined DSA_CLI if exist "%DSA_INSTALL%\dsa.exe" set "DSA_CLI=%DSA_INSTALL%\dsa.exe"

set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "KITSROOT=%ProgramFiles(x86)%\Windows Kits\10"
set "KITSLIB=%ProgramFiles(x86)%\Windows Kits\10\Lib"

if "%TEST%"=="1" (
    set "SCRIPT=%~dp0src\ui\dsawindowui.rs"
) else (
    set "MANIFEST=%~dp0src\Cargo.toml"
    set "SOURCE=%~dp0src\host\platform\windows\src\bin\dsa-app-window.rs"
    set "BIN_NAME=dsa-app-window"
)

if "%TEST%"=="0" if not exist "%SOURCE%" (
    echo [run_ui] Window host source not found: %SOURCE%
    pause
    exit /b 1
)
if "%TEST%"=="1" if not exist "%SCRIPT%" (
    echo [run_ui] Window UI source not found: %SCRIPT%
    pause
    exit /b 1
)

rem --- self-elevate when we need to write into the installed DSA folder -----
net session >nul 2>&1
if errorlevel 1 if not "%DSA_NO_REPLACE%"=="1" (
    echo [run_ui] Requesting administrator elevation to replace %DSA_INSTALL%...
    powershell -NoProfile -ExecutionPolicy Bypass -Command "$a = '%*'; if ([string]::IsNullOrWhiteSpace($a)) { $p = Start-Process -FilePath '%~f0' -Verb RunAs -PassThru -Wait } else { $p = Start-Process -FilePath '%~f0' -ArgumentList $a -Verb RunAs -PassThru -Wait }; exit $p.ExitCode"
    exit /b !errorlevel!
)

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
        echo [run_ui] Visual Studio 2022 Build Tools not found - cargo cannot link.
        pause
        exit /b 1
    )
    call "!VCVARS!" >nul 2>nul
    where link.exe >nul 2>nul
    if errorlevel 1 (
        echo [run_ui] link.exe missing after loading: !VCVARS!
        pause
        exit /b 1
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
    echo [run_ui] Windows 10/11 SDK not found - cargo cannot link.
    pause
    exit /b 1
)
set "WindowsSdkDir=!KITSROOT!\"
set "WindowsSDKVersion=!SDKVER!\"
set "PATH=!KITSROOT!\bin\!SDKVER!\x64;!PATH!"
set "LIB=!KITSLIB!\!SDKVER!\um\x64;!KITSLIB!\!SDKVER!\ucrt\x64;!LIB!"
set "INCLUDE=!KITSROOT!\Include\!SDKVER!\um;!KITSROOT!\Include\!SDKVER!\ucrt;!KITSROOT!\Include\!SDKVER!\shared;!INCLUDE!"

if "%DSA_OFFLINE%"=="1" set "CARGO_NET_OFFLINE=true"

if "%TEST%"=="1" (
    rem --- incremental cached build of the window UI into a temp folder ----
    rem dsawindowui.rs uses build.rs-generated themes + the windows crate, so
    rem it builds from the root manifest (only the changed file recompiles).
    set "WORK=%TEMP%\DSA Next Window Test"
    set "CARGO_TARGET_DIR=!WORK!\target"
    set "DSA_NEXT_HOME=!WORK!"
    if not exist "!WORK!" mkdir "!WORK!" >nul 2>&1
    set "DSA_NEXT_STATE_DIR=!WORK!"
    powershell -NoProfile -Command "$p=$env:DSA_NEXT_STATE_DIR; $j=@{InstallDir=$p;DownloadDir=$p} | ConvertTo-Json -Compress; [IO.File]::WriteAllText((Join-Path $p 'dsa-next-state.json'), $j, (New-Object Text.UTF8Encoding($false)))"
    echo [run_ui] --test: building src\ui\dsawindowui.rs ^(cached release^)...
    cargo build --release --offline --manifest-path "%~dp0Cargo.toml" --bin dsa-next-window
    if errorlevel 1 (
        echo [run_ui] Build failed.
        pause
        exit /b 1
    )
    set "BUILT=!CARGO_TARGET_DIR!\release\dsa-next-window.exe"
    if not exist "!BUILT!" (
        echo [run_ui] Built executable not found: !BUILT!
        exit /b 1
    )
    set "OUT=!WORK!\dsa-app-window.exe"
    copy /Y "!BUILT!" "!OUT!" >nul
    echo [run_ui] --test: built !OUT! ^(installed DSA untouched^)
    echo [run_ui] Temporary state file: !WORK!\dsa-next-state.json
) else (
    rem --- real upstream DSA app window host build --------------------------
    if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=%LOCALAPPDATA%\DSA Next\build-target"
    set "OUT=!CARGO_TARGET_DIR!\release\%BIN_NAME%.exe"
    echo [run_ui] Building real DSA window host: src\Cargo.toml, %BIN_NAME%, release...
    cargo build --release --manifest-path "%MANIFEST%" -p dsa-host-windows --bin %BIN_NAME%
    if errorlevel 1 (
        echo [run_ui] Build failed.
        pause
        exit /b 1
    )
    if not exist "!OUT!" (
        echo [run_ui] Built executable not found: !OUT!
        pause
        exit /b 1
    )
    echo [run_ui] Built: !OUT!

    set "PATCH_BAT=%~dp0scripts\patch-exe.bat"
    if not "%DSA_NO_PATCH%"=="1" if exist "%PATCH_BAT%" (
        echo [run_ui] Patching !OUT!...
        call "%PATCH_BAT%" "!OUT!" --version "%~dp0file_version_info.txt" --no-icon --no-strings
        if errorlevel 1 echo [run_ui] [WARN] Patch failed - continuing with the unpatched exe.
    )
    set "SIGN_BAT=%~dp0scripts\sign-exe.bat"
    if not "%DSA_NO_SIGN%"=="1" if exist "%SIGN_BAT%" (
        echo [run_ui] Signing !OUT!...
        call "%SIGN_BAT%" "!OUT!"
        if errorlevel 1 echo [run_ui] [WARN] Signing failed - continuing unsigned.
    )

    set "DEST=%DSA_INSTALL%\dsa-app-window.exe"
    if not "%DSA_NO_REPLACE%"=="1" (
        if not exist "%DEST%" (
            echo [run_ui] Installed window host not found: %DEST%
            pause
            exit /b 1
        )
        set "BACKUP=%DEST%.dsa-orig"
        if not exist "!BACKUP!" (
            echo [run_ui] Backing up original to !BACKUP!
            copy /Y "%DEST%" "!BACKUP!" >nul
            if errorlevel 1 (
                echo [run_ui] Could not create backup.
                pause
                exit /b 1
            )
        )
        echo [run_ui] Stopping DsaHost service and DSA window processes...
        sc stop DsaHost >nul 2>&1
        taskkill /F /IM dsa-wm.exe >nul 2>&1
        taskkill /F /IM dsa-app-window.exe >nul 2>&1
        powershell -NoProfile -Command "Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -like '%DSA_INSTALL%\apps\*' } | Stop-Process -Force -ErrorAction SilentlyContinue"
        echo [run_ui] Replacing %DEST% ...
        copy /Y "!OUT!" "%DEST%" >nul
        if errorlevel 1 (
            echo [run_ui] Failed to replace %DEST% - a DSA app window may still be open.
            pause
            exit /b 1
        )
        echo [run_ui] Replaced %DEST% ^(original backup: !BACKUP!^)
        if not "%DSA_NO_RESTART%"=="1" sc start DsaHost >nul 2>&1
    ) else (
        echo [run_ui] DSA_NO_REPLACE=1 - installed DSA was not modified.
    )
)

if not "%DSA_NO_LAUNCH%"=="1" (
    if "%TEST%"=="1" (
        echo [run_ui] Launching temporary window UI ^(--running^) ...
        start "" "!OUT!" --running
    ) else (
        echo [run_ui] Installed dsa-app-window.exe starts only when an app needs it; not launching an empty window.
    )
)
endlocal
exit /b 0
