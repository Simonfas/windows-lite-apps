@echo off
setlocal
cd /d "%~dp0"
echo [1/4] Checking Microsoft C++ Build Tools and Windows SDK...
where rc.exe >nul 2>nul
if errorlevel 1 (
  if not exist "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" goto :tools
  for /f "usebackq tokens=*" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do call "%%i\VC\Auxiliary\Build\vcvars64.bat"
)
where rc.exe >nul 2>nul || goto :tools
where link.exe >nul 2>nul || goto :tools
echo [2/4] Checking Rust toolchain...
where cargo.exe >nul 2>nul || goto :rust
where rustup.exe >nul 2>nul || goto :rust
rustup target add x86_64-pc-windows-msvc || goto :fail
echo [3/4] Running tests...
cargo test --target x86_64-pc-windows-msvc || goto :fail
echo [4/4] Building release...
cargo build --release --target x86_64-pc-windows-msvc || goto :fail
if not exist dist mkdir dist
copy /y "target\x86_64-pc-windows-msvc\release\SnippingToolLite.exe" "dist\SnippingToolLite.exe" >nul || goto :fail
echo Built: %~dp0dist\SnippingToolLite.exe
pause
exit /b 0
:tools
echo Install Visual Studio Build Tools with Desktop development with C++ and Windows SDK.
goto :fail
:rust
echo Install Rust from https://rustup.rs/ and reopen this window.
:fail
echo Build failed.
pause
exit /b 1
