param([switch]$Classic)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
Write-Host '[1/4] Checking Microsoft C++ Build Tools and Windows SDK...'
if (-not (Get-Command cl.exe -ErrorAction SilentlyContinue) -or -not (Get-Command rc.exe -ErrorAction SilentlyContinue)) {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path $vswhere)) { throw 'Install Visual Studio Build Tools with Desktop development with C++ and Windows SDK.' }
    $vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if (-not $vs) { throw 'Visual Studio C++ Build Tools were not found.' }
    $vc = Join-Path $vs 'VC\Auxiliary\Build\vcvars64.bat'
    if (-not (Test-Path $vc)) { throw 'vcvars64.bat was not found.' }
    $envLines = & cmd.exe /d /c "`"$vc`" >nul && set"
    if ($LASTEXITCODE -ne 0) { throw 'Could not initialize Visual C++ environment.' }
    foreach ($line in $envLines) { if ($line -match '^([^=]+)=(.*)$') { [Environment]::SetEnvironmentVariable($Matches[1],$Matches[2],'Process') } }
}
if (-not (Get-Command cl.exe -ErrorAction SilentlyContinue) -or -not (Get-Command rc.exe -ErrorAction SilentlyContinue)) { throw 'C++ compiler or Windows SDK resource compiler is missing.' }
Write-Host '[2/4] Checking Rust toolchain...'
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Install Rust from https://rustup.rs/ and choose the MSVC toolchain.' }
$target='x86_64-pc-windows-msvc'
if (Get-Command rustup -ErrorAction SilentlyContinue) { & rustup target add $target; if ($LASTEXITCODE -ne 0) { throw 'Could not install Windows Rust target.' } }
Write-Host '[3/4] Running tests...'
& cargo test --target $target
if ($LASTEXITCODE -ne 0) { throw 'Tests failed.' }
Write-Host '[4/4] Building release executable...'
& cargo build --release --target $target
if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }
New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item "target\$target\release\NotepadLite.exe" 'dist\NotepadLite.exe' -Force
Write-Host "Ready: $PSScriptRoot\dist\NotepadLite.exe" -ForegroundColor Green
Write-Host "Run install.bat to register Notepad Lite with Windows Open with (no administrator required)."
if (Test-Path "dist\Notepad.exe") { Write-Warning "An old Notepad.exe remains in dist. Use NotepadLite.exe instead." }
if (Test-Path "dist\WindowsLiteNotepad.exe") { Write-Warning "An old WindowsLiteNotepad.exe remains in dist. Use NotepadLite.exe instead." }
if ($Classic) {
    & cargo build --release --target $target --features classic --bin NotepadClassic
    if ($LASTEXITCODE -ne 0) { throw 'Classic release build failed.' }
    Copy-Item "target\$target\release\NotepadClassic.exe" 'dist\NotepadClassic.exe' -Force
    Write-Host "Ready: $PSScriptRoot\dist\NotepadClassic.exe" -ForegroundColor Green
}
