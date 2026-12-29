@echo off
setlocal EnableExtensions
cd /d "%~dp0"

rem ---------------------------------------------------------------------------
rem DSA Next - full source build
rem
rem   build.bat --offline    build everything locally from code with cached
rem                          crates/offline inputs; sign every EXE with the
rem                          local certificate into dist\DSA Next\ and build
rem                          the WiX setup.exe (add --install to copy the signed
rem                          build into C:\Program Files\DSA Next\)
rem   build.bat --online     build everything from source on GitHub Actions
rem                          (.github\workflows\build.yml) via `gh`
rem
rem Legacy switches still accepted: --own-setup, --nsi-setup (both use the
rem original DSA WiX/Burn setup.exe flow), --debug
rem ---------------------------------------------------------------------------

set "MODE="
set "PSARGS="
set "INSTALL=0"
for %%A in (%*) do (
    if /I "%%~A"=="--offline"  set "MODE=offline"
    if /I "%%~A"=="-Offline"   set "MODE=offline"
    if /I "%%~A"=="--online"   set "MODE=online"
    if /I "%%~A"=="-Online"    set "MODE=online"
    if /I "%%~A"=="--install"  set "INSTALL=1"
    if /I "%%~A"=="--debug"    set "PSARGS=!PSARGS! -DebugBuild"
    if /I "%%~A"=="--own-setup" set "PSARGS=!PSARGS! -OwnSetup"
    if /I "%%~A"=="--nsi-setup" set "PSARGS=!PSARGS! -NsiSetup"
)
if not defined MODE (
    if "%INSTALL%"=="1" (set "MODE=offline") else (set "MODE=offline")
)

if "%MODE%"=="online" (
    where gh >nul 2>nul
    if errorlevel 1 (
        echo [build] GitHub CLI ^(gh^) not found. Install gh and run `gh auth login`,
        echo         or push to GitHub to run .github\workflows\build.yml.
        exit /b 1
    )
    echo [build] Triggering full source build on GitHub Actions ^(build.yml^)...
    gh workflow run build.yml --ref main
    if errorlevel 1 (
        echo [build] Could not trigger the workflow. Check `gh auth status`.
        exit /b 1
    )
    echo [build] Workflow started. Watch it with: gh run watch
    exit /b 0
)

echo [build] Full offline build from local code...
if "%INSTALL%"=="1" set "PSARGS=!PSARGS! -Install"
powershell -NoProfile -ExecutionPolicy Bypass -File "scripts\build.ps1" -Offline%PSARGS%
if errorlevel 1 (
    echo [build] Build failed.
    exit /b 1
)
echo.
echo   Output : dist\DSA Next\
echo   Setup  : dist\DSA Next Setup.exe
if "%INSTALL%"=="1" echo   Install : C:\Program Files\DSA Next\
endlocal
exit /b 0
