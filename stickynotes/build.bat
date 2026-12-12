@echo off
setlocal
cd /d "%~dp0"
echo [1/4] Checking Microsoft C++ Build Tools and Windows SDK...
where cl.exe >nul 2>nul
if errorlevel 1 (
  if exist "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" (
    for /f "usebackq delims=" %%I in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do call "%%I\VC\Auxiliary\Build\vcvars64.bat"
  )
)
where cl.exe >nul 2>nul || goto :missingvs
where rc.exe >nul 2>nul || goto :missingvs
echo [2/4] Checking Rust toolchain...
where cargo.exe >nul 2>nul || goto :missingrust
rustup target add x86_64-pc-windows-msvc || goto :failed
echo [3/4] Running tests...
cargo test --target x86_64-pc-windows-msvc || goto :failed
echo [4/4] Building release...
cargo build --release --target x86_64-pc-windows-msvc || goto :failed
if not exist dist mkdir dist
copy /y "target\x86_64-pc-windows-msvc\release\StickyNotesLite.exe" "dist\StickyNotesLite.exe" >nul || goto :failed
echo.
echo Build complete: dist\StickyNotesLite.exe
pause
exit /b 0
:missingvs
echo Install Visual Studio Build Tools with Desktop development with C++ and Windows SDK.
goto :failed
:missingrust
echo Install Rust from https://rustup.rs/ and restart this terminal.
:failed
echo Build failed.
pause
exit /b 1
