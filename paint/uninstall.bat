@echo off
powershell.exe -NoProfile -File "%~dp0uninstall.ps1"
if errorlevel 1 exit /b 1
pause
