@echo off
setlocal
set "PY=D:\myproject\wsa_installer_download\venv\Scripts\python.exe"
if not exist "%PY%" (
    echo [!] WSA Installer venv python not found: %PY%
    exit /b 1
)
"%PY%" "%~dp0patch_exe.py" %*
exit /b %errorlevel%
