@echo off
setlocal EnableExtensions
cd /d "%~dp0"
echo [1/4] Checking Microsoft C++ Build Tools and Windows SDK...
where link.exe >nul 2>nul
if errorlevel 1 (
  if exist "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" (
    for /f "usebackq delims=" %%I in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do (
      if exist "%%I\VC\Auxiliary\Build\vcvars64.bat" call "%%I\VC\Auxiliary\Build\vcvars64.bat"
    )
  )
)
where link.exe >nul 2>nul
if errorlevel 1 (
  echo ERROR: Install Visual Studio Build Tools with Desktop development with C++ and Windows SDK.
  echo https://visualstudio.microsoft.com/visual-cpp-build-tools/
  goto :fail
)
echo [2/4] Checking Rust toolchain...
where cargo.exe >nul 2>nul
if errorlevel 1 if exist "%USERPROFILE%\.cargo\bin\cargo.exe" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo.exe >nul 2>nul
if errorlevel 1 (
  echo ERROR: Install Rust from https://rustup.rs/ and restart this script.
  goto :fail
)
where rustup.exe >nul 2>nul
if not errorlevel 1 (
  rustup target add x86_64-pc-windows-msvc
  if errorlevel 1 goto :fail
)
echo [3/4] Running tests...
cargo test --locked --target x86_64-pc-windows-msvc
if errorlevel 1 goto :fail
echo [4/4] Building optimized release...
cargo build --locked --release --target x86_64-pc-windows-msvc
if errorlevel 1 goto :fail
if not exist dist mkdir dist
copy /y "target\x86_64-pc-windows-msvc\release\TaskManagerLite10.exe" "dist\TaskManagerLite10.exe" >nul
if errorlevel 1 goto :fail
echo.
echo Build complete: %CD%\dist\TaskManagerLite10.exe
if /i not "%~1"=="--no-pause" pause
exit /b 0
:fail
echo.
echo Build failed. Review the error messages above.
if /i not "%~1"=="--no-pause" pause
exit /b 1
