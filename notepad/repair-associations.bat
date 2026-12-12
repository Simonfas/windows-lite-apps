@echo off
setlocal
powershell -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0repair-associations.ps1"
set "RESULT=%ERRORLEVEL%"
if not "%RESULT%"=="0" echo Repair stopped. See the messages above.
pause
exit /b %RESULT%
