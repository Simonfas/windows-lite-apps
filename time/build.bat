@echo off
setlocal EnableExtensions EnableDelayedExpansion
cd /d "%~dp0"
echo [1/5] Checking Microsoft C++ Build Tools and Windows SDK...
where cl.exe >nul 2>nul
if errorlevel 1 (
    set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
    if exist "!VSWHERE!" (
        for /f "usebackq delims=" %%I in (`"!VSWHERE!" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSROOT=%%I"
    )
    if defined VSROOT call "!VSROOT!\VC\Auxiliary\Build\vcvars64.bat"
)
where cl.exe >nul 2>nul
if errorlevel 1 (
    echo ERROR: Install Visual Studio Build Tools with Desktop development with C++ and Windows SDK.
    echo https://visualstudio.microsoft.com/downloads/
    goto fail
)
echo [2/5] Checking Rust toolchain...
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo.exe >nul 2>nul
if errorlevel 1 (
    echo ERROR: Install Rust from https://rustup.rs/ and run build.bat again.
    goto fail
)
where rustup.exe >nul 2>nul
if not errorlevel 1 (
    rustup target add x86_64-pc-windows-msvc
    if errorlevel 1 goto fail
)
echo [3/5] Preparing offline world city database...
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0build-cities.ps1"
if errorlevel 1 goto fail
rem Treat Rust compiler warnings as errors in both test and release builds.
set "RUSTFLAGS=%RUSTFLAGS% -D warnings"
echo [4/5] Running tests...
cargo test --locked --target x86_64-pc-windows-msvc
if errorlevel 1 goto fail
echo [5/5] Building optimized Time.exe...
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0build-release.ps1"
if errorlevel 1 goto fail
echo.
echo Build complete: %~dp0dist\Time.exe
pause
exit /b 0
:fail
echo.
echo Build failed. See the error above.
pause
exit /b 1
