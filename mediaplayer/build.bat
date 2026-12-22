@echo off
setlocal EnableExtensions DisableDelayedExpansion
cd /d "%~dp0"
set "MPL_NO_PAUSE=0"
set "MPL_COMPILE_ONLY=0"
:args
if "%~1"=="" goto begin
if /i "%~1"=="--no-pause" (
  set "MPL_NO_PAUSE=1"
  shift
  goto args
)
if /i "%~1"=="--compile-only" (
  set "MPL_COMPILE_ONLY=1"
  shift
  goto args
)
echo Unknown argument: %~1
set "RESULT=2"
goto finish
:begin
powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0build.ps1"
set "RESULT=%ERRORLEVEL%"
:finish
if not "%RESULT%"=="0" echo Build failed with exit code %RESULT%.
if "%MPL_NO_PAUSE%"=="0" pause
exit /b %RESULT%
