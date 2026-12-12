@echo off
cd /d "%~dp0"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0benchmark.ps1" -CompareWindowsCalculator
pause
