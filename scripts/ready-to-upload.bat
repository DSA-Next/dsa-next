@echo off
setlocal
title DSA Next - Ready to Upload
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0ready-to-upload.ps1" %*
set "RC=%ERRORLEVEL%"
echo.
if defined WSA_NO_PAUSE exit /b %RC%
pause
exit /b %RC%
