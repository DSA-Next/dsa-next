@echo off
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0push-docs.ps1" %*
exit /b %ERRORLEVEL%
