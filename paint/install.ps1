$ErrorActionPreference = 'Stop'
$source = Join-Path $PSScriptRoot 'dist\PaintLite.exe'
if (-not (Test-Path -LiteralPath $source -PathType Leaf)) { throw 'Run build.bat first.' }
$target = Join-Path $env:LOCALAPPDATA 'Programs\PaintLite'
New-Item -ItemType Directory -Force -Path $target | Out-Null
$exe = Join-Path $target 'PaintLite.exe'
Copy-Item -LiteralPath $source -Destination $exe -Force
$start = Join-Path ([Environment]::GetFolderPath('Programs')) 'PaintLite.lnk'
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut($start)
$link.TargetPath = $exe
$link.WorkingDirectory = $target
$link.IconLocation = "$exe,0"
$link.Save()
Write-Host "Installed PaintLite: $exe"
Write-Host 'No file associations, registry defaults or other applications were modified.'
