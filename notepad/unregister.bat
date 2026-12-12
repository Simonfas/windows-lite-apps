@echo off
setlocal
powershell -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" -Unregister
set "RESULT=%ERRORLEVEL%"
if not "%RESULT%"=="0" echo Unregistration failed. See the messages above.
pause
exit /b %RESULT%
