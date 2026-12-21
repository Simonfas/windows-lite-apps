@echo off
setlocal EnableExtensions EnableDelayedExpansion
cd /d "%~dp0"
set "NO_PAUSE="
set "SKIP_ARM64="
for %%A in (%*) do (
    if /i "%%~A"=="--no-pause" set "NO_PAUSE=1"
    if /i "%%~A"=="--skip-arm64" set "SKIP_ARM64=1"
)

echo [1/5] Checking Microsoft C++ Build Tools and Windows SDK...
where cl.exe >nul 2>nul
if errorlevel 1 (
    set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
    if exist "!VSWHERE!" (
        for /f "usebackq delims=" %%I in (`"!VSWHERE!" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSROOT=%%I"
    )
    if defined VSROOT call "!VSROOT!\VC\Auxiliary\Build\vcvars64.bat" >nul
)
where cl.exe >nul 2>nul
if errorlevel 1 (
    echo ERROR: Install Visual Studio Build Tools with Desktop development with C++ and the Windows SDK.
    echo https://visualstudio.microsoft.com/downloads/
    goto fail
)

echo [2/5] Checking Rust toolchains...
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
    rustup target add aarch64-pc-windows-msvc
    if errorlevel 1 goto fail
)

echo [3/5] Running unit tests...
cargo test --locked --target x86_64-pc-windows-msvc
if errorlevel 1 goto fail

echo [4/5] Building the x64 release installers...
cargo build --release --locked --target x86_64-pc-windows-msvc
if errorlevel 1 goto fail

if not exist "dist" mkdir "dist"
if exist "dist\WindowsLiteInstaller.exe" del /F /Q "dist\WindowsLiteInstaller.exe"
copy /Y "target\x86_64-pc-windows-msvc\release\WindowsLiteInstaller10.exe" "dist\WindowsLiteInstaller10.exe" >nul
if errorlevel 1 goto fail
copy /Y "target\x86_64-pc-windows-msvc\release\WindowsLiteInstaller11.exe" "dist\WindowsLiteInstaller11.exe" >nul
if errorlevel 1 goto fail

if defined SKIP_ARM64 (
    echo [5/5] Skipping ARM64 installers because --skip-arm64 was given.
    goto complete
)

echo [5/5] Building the ARM64 release installers...
set "ARM64_LINK_DIR="
if defined WLI_ARM64_LINK_DIR set "ARM64_LINK_DIR=%WLI_ARM64_LINK_DIR%"
if not defined ARM64_LINK_DIR if exist "%VCToolsInstallDir%bin\Hostx64\arm64\link.exe" set "ARM64_LINK_DIR=%VCToolsInstallDir%bin\Hostx64\arm64"
if not defined ARM64_LINK_DIR (
    echo ERROR: ARM64 build tools were not found.
    echo Install the MSVC ARM64 build tools component in Visual Studio Installer:
    echo   MSVC v143 - VS 2022 C++ ARM64/ARM64EC build tools
    echo or the matching ARM64 component for your Visual Studio version.
    echo Alternatively set WLI_ARM64_LINK_DIR and WLI_ARM64_LIB to an ARM64 toolchain.
    echo Pass --skip-arm64 to build only the x64 installers.
    goto fail
)
if not exist "%WindowsSdkDir%Lib\%WindowsSDKLibVersion%um\arm64\kernel32.lib" (
    echo ERROR: Windows SDK ARM64 libraries were not found.
    echo Install the Windows SDK component for ARM64 in Visual Studio Installer.
    goto fail
)

set "ARM64_LIB_DIRS="
if defined WLI_ARM64_LIB set "ARM64_LIB_DIRS=%WLI_ARM64_LIB%"
if exist "%VCToolsInstallDir%lib\arm64\msvcrt.lib" set "ARM64_LIB_DIRS=%ARM64_LIB_DIRS%;%VCToolsInstallDir%lib\arm64"
if exist "%VCToolsInstallDir%lib\onecore\arm64\msvcrt.lib" set "ARM64_LIB_DIRS=%ARM64_LIB_DIRS%;%VCToolsInstallDir%lib\onecore\arm64"
set "ARM64_LIB=%ARM64_LIB_DIRS%;%WindowsSdkDir%Lib\%WindowsSDKLibVersion%um\arm64;%WindowsSdkDir%Lib\%WindowsSDKLibVersion%ucrt\arm64;%LIB%"
set "PATH=%ARM64_LINK_DIR%;%PATH%"
set "LIB=%ARM64_LIB%"
cargo build --release --locked --target aarch64-pc-windows-msvc
if errorlevel 1 goto fail

copy /Y "target\aarch64-pc-windows-msvc\release\WindowsLiteInstaller10.exe" "dist\WindowsLiteInstaller10-arm64.exe" >nul
if errorlevel 1 goto fail
copy /Y "target\aarch64-pc-windows-msvc\release\WindowsLiteInstaller11.exe" "dist\WindowsLiteInstaller11-arm64.exe" >nul
if errorlevel 1 goto fail

:complete
echo.
echo Build complete:
echo   %~dp0dist\WindowsLiteInstaller10.exe
echo   %~dp0dist\WindowsLiteInstaller11.exe
if not defined SKIP_ARM64 (
    echo   %~dp0dist\WindowsLiteInstaller10-arm64.exe
    echo   %~dp0dist\WindowsLiteInstaller11-arm64.exe
)
if not defined NO_PAUSE pause
exit /b 0

:fail
echo.
echo Build failed. See the error above.
if not defined NO_PAUSE pause
exit /b 1
