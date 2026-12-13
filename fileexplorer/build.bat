@echo off
setlocal EnableExtensions
cd /d "%~dp0"
title File Explorer Lite 1.0.12 - Build

echo [1/4] Checking Microsoft C++ Build Tools and Windows SDK...
where rc.exe >nul 2>nul
if errorlevel 1 (
  if not exist "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" goto :missingvs
  for /f "usebackq tokens=*" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do (
    call "%%i\VC\Auxiliary\Build\vcvars64.bat"
  )
)
where rc.exe >nul 2>nul || goto :missingvs
where link.exe >nul 2>nul || goto :missingvs

echo [2/4] Checking Rust toolchain...
where cargo.exe >nul 2>nul || goto :missingrust
rustup target add x86_64-pc-windows-msvc || goto :fail

echo [3/4] Running tests...
cargo test --offline --target x86_64-pc-windows-msvc || goto :fail

echo [4/4] Building optimized release...
cargo build --release --offline --target x86_64-pc-windows-msvc || goto :fail
if not exist dist mkdir dist
copy /y "target\x86_64-pc-windows-msvc\release\FileExplorerLite.exe" "dist\FileExplorerLite.exe" >nul || goto :fail
echo.
echo Build completed: %cd%\dist\FileExplorerLite.exe
pause
exit /b 0
:missingvs
echo Install Visual Studio C++ Build Tools with the Windows 10 or 11 SDK.
goto :fail
:missingrust
echo Install Rust MSVC from https://rustup.rs/ and reopen this terminal.
:fail
echo Build failed. Review the error above.
pause
exit /b 1
