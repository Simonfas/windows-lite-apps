@echo off
setlocal
cd /d "%~dp0"
where cargo.exe >nul 2>nul || (
  echo Rust is not installed or is not in PATH.
  echo Install Rust from https://rustup.rs/ and reopen this window.
  pause
  exit /b 1
)
where rustup.exe >nul 2>nul || (
  echo rustup is required to select the Windows x64 target.
  pause
  exit /b 1
)
set "TARGET=x86_64-pc-windows-msvc"
rustup target add %TARGET% || goto :fail
cargo build --release --target %TARGET% || goto :fail
copy /y "target\%TARGET%\release\PhotoViewerLite.exe" "PhotoViewerLite.exe" >nul || goto :fail
echo Built: %~dp0PhotoViewerLite.exe
pause
exit /b 0
:fail
echo Build failed. Install Visual Studio Build Tools with Desktop development with C++ if the MSVC linker is missing.
pause
exit /b 1
