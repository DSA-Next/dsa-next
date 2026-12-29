@echo off
setlocal EnableExtensions EnableDelayedExpansion
cd /d "%~dp0"
rem ---------------------------------------------------------------------------
rem DSA Next - run.bat (DSA Settings UI)
rem
rem Compilation method: rust-script cached single-file build. It generates a
rem small Cargo package under %LOCALAPPDATA%\rust-script\projects and builds
rem src\ui\dsasettingui.rs into a reusable target dir, so repeat runs recompile
rem only this one file (no full workspace rebuild).
rem
rem   run.bat          build dsasettingui.rs, sign, replace installed
rem                    C:\Program Files\DSA Next\settings\DsaSettings.exe, launch
rem   run.bat --test   build + run from a temp folder only
rem                    (installed DSA and its state are untouched)
rem
rem Environment knobs:
rem   DSA_INSTALL=...   override installed DSA Next folder
rem   DSA_CLI=...       override the dsa.exe used by the real settings pages
rem   DSA_NO_PATCH=1    skip version patch
rem   DSA_NO_SIGN=1     skip Authenticode signing
rem   DSA_NO_LAUNCH=1   build/replace only
rem ---------------------------------------------------------------------------

set "TEST=0"
if /i "%~1"=="--test" set "TEST=1"
if /i "%~1"=="-test" set "TEST=1"
set "SCRIPT=%~dp0src\ui\dsasettingui.rs"
set "EXE_NAME=DsaSettings.exe"
if not defined DSA_INSTALL set "DSA_INSTALL=C:\Program Files\DSA Next"
set "DEST=%DSA_INSTALL%\settings\%EXE_NAME%"
if not defined DSA_NEXT_ASSETS set "DSA_NEXT_ASSETS=%~dp0assets"
if not defined DSA_CLI if exist "%DSA_INSTALL%\dsa.exe" set "DSA_CLI=%DSA_INSTALL%\dsa.exe"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "KITSROOT=%ProgramFiles(x86)%\Windows Kits\10"
set "KITSLIB=%ProgramFiles(x86)%\Windows Kits\10\Lib"

if not exist "%SCRIPT%" (
    echo [run] Settings UI source not found: %SCRIPT%
    pause
    exit /b 1
)

if "%TEST%"=="0" (
    net session >nul 2>&1
    if errorlevel 1 (
        echo [run] Requesting administrator elevation to replace %DEST%...
        powershell -NoProfile -ExecutionPolicy Bypass -Command "$p = Start-Process -FilePath '%~f0' -ArgumentList '%*' -Verb RunAs -PassThru -Wait; exit $p.ExitCode"
        exit /b !errorlevel!
    )
)

rem --- MSVC environment (link.exe) ---------------------------------------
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
    if defined VCVARS call "!VCVARS!" >nul 2>nul
)

rem --- Windows SDK (rc.exe, kernel32.lib) --------------------------------
set "HAS_KITS="
if defined WindowsSdkDir if exist "!WindowsSdkDir!Lib\*!um\x64\kernel32.lib" set "HAS_KITS=1"
if not defined HAS_KITS if exist "%KITSROOT%\Include" (
    for /f "delims=" %%V in ('dir /b /ad /o-n "%KITSROOT%\Include" 2^>nul') do (
        if not defined HAS_KITS if exist "%KITSLIB%\%%V\um\x64\kernel32.lib" if exist "%KITSROOT%\bin\%%V\x64\rc.exe" (
            set "WindowsSdkDir=%KITSROOT%\"
            set "WindowsSdkVersion=%%V\"
            set "WindowsSdkBinPath=%KITSROOT%\bin\"
            set "PATH=%KITSROOT%\bin\%%V\x64;%KITSROOT%\bin\x64;!PATH!"
            set "LIB=!LIB!;%KITSLIB%\%%V\um\x64;%KITSLIB%\%%V\ucrt\x64"
            set "INCLUDE=!INCLUDE!;%KITSROOT%\Include\%%V\ucrt;%KITSROOT%\Include\%%V\shared;%KITSROOT%\Include\%%V\um;%KITSROOT%\Include\%%V\winrt;%KITSROOT%\Include\%%V\cppwinrt"
            set "LIBPATH=!LIBPATH!;%KITSLIB%\%%V\ucrt\x64;%KITSLIB%\%%V\um\x64"
            set "HAS_KITS=1"
        )
    )
)
if not defined HAS_KITS if exist "%KITSROOT%\Include" (
    for /f "delims=" %%V in ('dir /b /ad /o-n "%KITSROOT%\Include" 2^>nul') do (
        if not defined HAS_KITS if exist "%KITSLIB%\%%V\um\x64\kernel32.lib" (
            set "WindowsSdkDir=%KITSROOT%\"
            set "WindowsSdkVersion=%%V\"
            set "WindowsSdkBinPath=%KITSROOT%\bin\"
            for /f "delims=" %%R in ('dir /b /ad /o-n "%KITSROOT%\bin\10.*" 2^>nul') do (
                if exist "%KITSROOT%\bin\%%R\x64\rc.exe" set "PATH=%KITSROOT%\bin\%%R\x64;%KITSROOT%\bin\x64;!PATH!"
            )
            set "LIB=!LIB!;%KITSLIB%\%%V\um\x64;%KITSLIB%\%%V\ucrt\x64"
            set "INCLUDE=!INCLUDE!;%KITSROOT%\Include\%%V\ucrt;%KITSROOT%\Include\%%V\shared;%KITSROOT%\Include\%%V\um;%KITSROOT%\Include\%%V\winrt;%KITSROOT%\Include\%%V\cppwinrt"
            set "LIBPATH=!LIBPATH!;%KITSLIB%\%%V\ucrt\x64;%KITSLIB%\%%V\um\x64"
            set "HAS_KITS=1"
        )
    )
)
if not defined HAS_KITS (
    for /d %%D in ("!LOCALAPPDATA!\Microsoft\WinGet\Packages\Microsoft.WindowsSDK.10*_x64__8wekyb3d8bbwe") do (
        if not defined HAS_KITS if exist "%%D\bin\*\x64\rc.exe" if exist "%%D\Lib\*\um\x64\kernel32.lib" (
            for /f "delims=" %%V in ('dir /b /ad /o-n "%%D\Lib" 2^>nul') do (
                if not defined HAS_KITS if exist "%%D\Lib\%%V\um\x64\kernel32.lib" (
                    set "WindowsSdkDir=%%D\"
                    set "WindowsSdkVersion=%%V\"
                    set "WindowsSdkBinPath=%%D\bin\"
                    set "PATH=%%D\bin\%%V\x64;%%D\bin\x64;!PATH!"
                    set "LIB=!LIB!;%%D\Lib\%%V\um\x64;%%D\Lib\%%V\ucrt\x64"
                    set "INCLUDE=!INCLUDE!;%%D\Include\%%V\ucrt;%%D\Include\%%V\shared;%%D\Include\%%V\um;%%D\Include\%%V\winrt;%%D\Include\%%V\cppwinrt"
                    set "LIBPATH=!LIBPATH!;%%D\Lib\%%V\ucrt\x64;%%D\Lib\%%V\um\x64"
                    set "HAS_KITS=1"
                )
            )
        )
    )
)
where link.exe >nul 2>nul
if errorlevel 1 (
    echo [run] MSVC linker ^(link.exe^) not found.
    echo        Install Visual Studio Build Tools with Desktop development with C++.
    exit /b 1
)
if not defined HAS_KITS (
    echo [run] Windows SDK libs not found ^(kernel32.lib / rc.exe^).
    exit /b 1
)

if not exist "%USERPROFILE%\.cargo\bin\rust-script.exe" (
    echo [run] rust-script not found. Installing it now ^(one time^)...
    cargo install rust-script --quiet
    if errorlevel 1 exit /b 1
)

rem --- rust-script cached package -> incremental cargo release build ------
for /f "usebackq delims=" %%P in (`rust-script -p "%SCRIPT%"`) do set "PKG=%%P"
if not defined PKG (
    echo [run] rust-script failed to create the build package.
    exit /b 1
)

if "%TEST%"=="1" (
    set "WORK=%TEMP%\DSA Next Test"
    set "CARGO_TARGET_DIR=!WORK!\target"
    set "DSA_NEXT_HOME=!WORK!"
    rem Test mode shows DSA's real settings inside the DSA Next UI
    rem (not the installer placeholder), against the temp directory.
    set "DSA_NEXT_TEST=1"
) else (
    set "WORK=%TEMP%\dsa-next-settings-ui"
    if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=%LOCALAPPDATA%\DSA Next\ui-target"
    set "DSA_NEXT_HOME=%DSA_INSTALL%"
)
if not exist "!WORK!" mkdir "!WORK!" >nul 2>&1

if exist "%~dp0Cargo.lock" copy /Y "%~dp0Cargo.lock" "!PKG!\Cargo.lock" >nul
echo [run] Building src\ui\dsasettingui.rs ^(rust-script cached release^)...
cargo build --release --offline --manifest-path "!PKG!\Cargo.toml" --target-dir "!CARGO_TARGET_DIR!"
if errorlevel 1 (
    echo [run] Build failed.
    if "%TEST%"=="0" pause
    exit /b 1
)
set "BUILT="
for /f "usebackq delims=" %%E in (`dir /b /s "!CARGO_TARGET_DIR!\release\dsasettingui_*.exe" 2^>nul`) do set "BUILT=%%E"
if not defined BUILT (
    echo [run] Built executable not found.
    exit /b 1
)
if "%TEST%"=="1" (
    set "OUT=!WORK!\DsaSettings-test-%RANDOM%.exe"
) else (
    set "OUT=!WORK!\%EXE_NAME%"
)
copy /Y "!BUILT!" "!OUT!" >nul
if errorlevel 1 exit /b 1
echo [run] Built: !OUT!

if "%TEST%"=="0" (
    if not "%DSA_NO_PATCH%"=="1" if exist "%~dp0scripts\patch-exe.bat" (
        echo [run] Patching version info...
        call "%~dp0scripts\patch-exe.bat" "!OUT!" --version "%~dp0file_version_info.txt" --no-icon --no-strings
        if errorlevel 1 echo [run] [WARN] Patch failed - continuing unpatched.
    )
    if not "%DSA_NO_SIGN%"=="1" if exist "%~dp0scripts\sign-exe.bat" (
        echo [run] Signing !OUT!...
        call "%~dp0scripts\sign-exe.bat" "!OUT!"
        if errorlevel 1 echo [run] [WARN] Signing failed - continuing unsigned.
    )
    if not exist "%DSA_INSTALL%" (
        echo [run] Installed DSA Next folder not found: %DSA_INSTALL%
        pause
        exit /b 1
    )
    if not exist "%DSA_INSTALL%\settings" mkdir "%DSA_INSTALL%\settings" >nul 2>&1
    set "BACKUP=%DEST%.dsa-orig"
    if exist "%DEST%" if not exist "!BACKUP!" copy /Y "%DEST%" "!BACKUP!" >nul
    taskkill /F /IM DsaSettings.exe >nul 2>&1
    echo [run] Replacing %DEST% ...
    copy /Y "!OUT!" "%DEST%" >nul
    if errorlevel 1 (
        echo [run] Failed to replace %DEST%.
        pause
        exit /b 1
    )
    echo [run] Replaced %DEST% ^(backup: !BACKUP!^)
    if not exist "%DSA_INSTALL%\dsa-next-state.json" (
        powershell -NoProfile -Command "$p=$env:DSA_INSTALL; $j=@{InstallDir=$p;DownloadDir=$p} | ConvertTo-Json -Compress; [IO.File]::WriteAllText((Join-Path $p 'dsa-next-state.json'), $j, (New-Object Text.UTF8Encoding($false)))"
    )
    echo [run] State file: %DSA_INSTALL%\dsa-next-state.json
) else (
    rem JSON-driven destination lives in the temp folder, no ProgramData.
    set "DSA_NEXT_STATE_DIR=!WORK!"
    powershell -NoProfile -Command "$p=$env:DSA_NEXT_STATE_DIR; $j=@{InstallDir=$p;DownloadDir=$p} | ConvertTo-Json -Compress; [IO.File]::WriteAllText((Join-Path $p 'dsa-next-state.json'), $j, (New-Object Text.UTF8Encoding($false)))"
    echo [run] --test mode: real DSA settings inside DSA Next UI, temp folder only.
    echo [run] Installed DSA was not modified. State file: !WORK!\dsa-next-state.json
)

if not "%DSA_NO_LAUNCH%"=="1" (
    if "%TEST%"=="1" (
        echo [run] Launching !OUT! ...
        start "" "!OUT!"
    ) else (
        echo [run] Launching %DEST% ...
        start "" "%DEST%"
    )
)
endlocal
exit /b 0
