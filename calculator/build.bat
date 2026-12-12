@echo off
setlocal EnableExtensions DisableDelayedExpansion
cd /d "%~dp0"
title Calculator - Build
set "TARGET=x86_64-pc-windows-msvc"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"

echo [1/4] Checking Microsoft C++ Build Tools and Windows SDK...
call :find_tools
if not errorlevel 1 goto rust_check

echo Required C++ compiler or Windows SDK is missing.
echo Downloading official Visual Studio 2022 Build Tools from Microsoft.
echo Administrator approval may be required. Setup may download several GB.
set "VS_INSTALL_PATH=%ProgramFiles(x86)%\Microsoft Visual Studio\2022\BuildTools"
set "VS_OPERATION="
if exist "%VSWHERE%" for /f "usebackq delims=" %%I in (`"%VSWHERE%" -products Microsoft.VisualStudio.Product.BuildTools -version "[17.0,18.0)" -latest -property installationPath`) do (
    set "VS_INSTALL_PATH=%%I"
    set "VS_OPERATION=modify"
)
rem Download to a unique temporary directory and verify Microsoft signature.
rem Only the installer is elevated, never Cargo or the project source.
powershell.exe -NoLogo -NoProfile -Command "$ErrorActionPreference='Stop'; $d=Join-Path ([IO.Path]::GetTempPath()) ('CalculatorBuildTools-'+[guid]::NewGuid()); New-Item -ItemType Directory -Path $d | Out-Null; try { $p=Join-Path $d 'vs_buildtools.exe'; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -UseBasicParsing -Uri 'https://aka.ms/vs/17/release/vs_buildtools.exe' -OutFile $p; $s=Get-AuthenticodeSignature -FilePath $p; if($s.Status -ne 'Valid' -or $s.SignerCertificate.Subject -notmatch '(^|,\s*)O=Microsoft Corporation(,|$)'){throw 'Microsoft installer signature could not be verified.'}; $q=[char]34; $a=@('--installPath',($q+$env:VS_INSTALL_PATH+$q),'--add','Microsoft.VisualStudio.Workload.VCTools','--add','Microsoft.VisualStudio.Component.VC.Tools.x86.x64','--add','Microsoft.VisualStudio.Component.Windows11SDK.26100','--passive','--wait','--norestart'); if($env:VS_OPERATION -eq 'modify'){$a=@('modify','--channelId','VisualStudio.17.Release')+$a}; $r=Start-Process -FilePath $p -ArgumentList $a -Verb RunAs -Wait -PassThru; exit $r.ExitCode } catch { Write-Host $_ -ForegroundColor Red; exit 1 } finally { Remove-Item -LiteralPath $d -Recurse -Force -ErrorAction SilentlyContinue }"
set "INSTALL_RESULT=%ERRORLEVEL%"
if "%INSTALL_RESULT%"=="3010" goto restart_required
if "%INSTALL_RESULT%"=="1641" goto restart_required
if not "%INSTALL_RESULT%"=="0" (
    echo Visual Studio setup failed. Exit code: %INSTALL_RESULT%
    goto failed
)
call :find_tools
if errorlevel 1 (
    echo Setup finished, but the x64 compiler or Windows SDK could not be detected.
    echo Restart Windows and try again. Check Visual Studio Installer if needed.
    goto failed
)

:rust_check
echo [2/4] Checking Rust toolchain...
where cargo.exe >nul 2>nul
if errorlevel 1 goto rust_missing
where rustup.exe >nul 2>nul
if errorlevel 1 goto rust_missing
rustup target add %TARGET%
if errorlevel 1 goto failed

echo [3/4] Running tests...
cargo test --target %TARGET%
if errorlevel 1 goto failed

echo [4/4] Building Calculator...
cargo build --release --target %TARGET%
if errorlevel 1 goto failed
if not exist dist mkdir dist
copy /y "target\%TARGET%\release\Calculator.exe" "dist\Calculator.exe" >nul
if errorlevel 1 goto failed
echo.
echo Built: %~dp0dist\Calculator.exe
pause
exit /b 0

:find_tools
rem Reuse a suitable existing Visual Studio or standalone Build Tools installation.
if not exist "%VSWHERE%" exit /b 1
set "VS_FOUND="
for /f "usebackq delims=" %%I in (`"%VSWHERE%" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do if not defined VS_FOUND call :try_tools "%%I"
if defined VS_FOUND exit /b 0
exit /b 1

:try_tools
if not exist "%~1\VC\Auxiliary\Build\vcvars64.bat" exit /b 1
set "WindowsSdkDir="
set "WindowsSDKVersion="
call "%~1\VC\Auxiliary\Build\vcvars64.bat" >nul 2>nul
if errorlevel 1 exit /b 1
if not defined WindowsSdkDir exit /b 1
if not defined WindowsSDKVersion exit /b 1
if not exist "%WindowsSdkDir%Lib\%WindowsSDKVersion%um\x64\kernel32.lib" exit /b 1
if not exist "%WindowsSdkDir%Lib\%WindowsSDKVersion%ucrt\x64\ucrt.lib" exit /b 1
where cl.exe >nul 2>nul
if errorlevel 1 exit /b 1
where link.exe >nul 2>nul
if errorlevel 1 exit /b 1
where rc.exe >nul 2>nul
if errorlevel 1 exit /b 1
set "VS_FOUND=1"
echo C++ Build Tools and Windows SDK are ready.
exit /b 0

:rust_missing
echo Rust is missing. Install Rust from https://rustup.rs/ and run build.bat again.
echo Choose the MSVC toolchain. C++ Build Tools are already prepared.
goto failed

:restart_required
echo Visual Studio requires a Windows restart. Restart and run build.bat again.
pause
exit /b 3010

:failed
echo.
echo Build failed. See the error above.
pause
exit /b 1
