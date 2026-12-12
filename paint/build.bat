@echo off
setlocal EnableExtensions
cd /d "%~dp0"
echo [1/4] Checking Microsoft C++ Build Tools and Windows SDK...
where cl.exe >nul 2>nul
if errorlevel 1 (
    set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
    call :init_vs
    if errorlevel 1 goto :failed
)
where rc.exe >nul 2>nul
if errorlevel 1 (
    echo Windows SDK rc.exe not found. Install the Desktop development with C++ workload and a Windows SDK.
    goto :failed
)
echo [2/4] Checking Rust toolchain...
where cargo.exe >nul 2>nul
if errorlevel 1 (
    echo Rust not found. Install stable Rust from https://rustup.rs/ and reopen this terminal.
    goto :failed
)
rustup target add x86_64-pc-windows-msvc
if errorlevel 1 goto :failed
echo [3/4] Running tests and checking Windows code...
cargo test --target x86_64-pc-windows-msvc
if errorlevel 1 goto :failed
echo [4/4] Building optimized PaintLite.exe...
cargo build --release --target x86_64-pc-windows-msvc
if errorlevel 1 goto :failed
if not exist "dist" mkdir "dist"
copy /y "target\x86_64-pc-windows-msvc\release\paint_lite.exe" "dist\PaintLite.exe" >nul
if errorlevel 1 goto :failed
echo Build complete: %CD%\dist\PaintLite.exe
if not "%~1"=="--no-pause" pause
exit /b 0
:init_vs
if not exist "%VSWHERE%" (
    echo Visual Studio Installer not found. Install Microsoft C++ Build Tools.
    exit /b 1
)
for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSINSTALL=%%i"
if not defined VSINSTALL exit /b 1
call "%VSINSTALL%\VC\Auxiliary\Build\vcvars64.bat"
exit /b %errorlevel%
:failed
echo Build failed. See the error above. No previous EXE was overwritten.
if not "%~1"=="--no-pause" pause
exit /b 1
