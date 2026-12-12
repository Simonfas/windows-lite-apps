@echo off
setlocal
cd /d "%~dp0"
if not exist "dist\PaintLite.exe" (
    echo Build PaintLite first with build.bat.
    pause
    exit /b 1
)
powershell.exe -NoProfile -File "%~dp0install.ps1"
if errorlevel 1 (
    echo Installation failed. See the message above.
    pause
    exit /b 1
)
pause
