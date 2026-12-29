@echo off
setlocal
title DSA Next - Verify Signed Files
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0verify-signed-files.ps1" %*
set "RC=%ERRORLEVEL%"
echo.
if defined WSA_NO_PAUSE exit /b %RC%
pause
exit /b %RC%
