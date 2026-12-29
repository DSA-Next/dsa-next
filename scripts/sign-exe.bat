@echo off
setlocal
if "%~1"=="" (
    echo Usage: sign-exe.bat "path\to\app.exe"
    exit /b 1
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0sign-exe.ps1" -ExePath "%~1"
exit /b %errorlevel%
