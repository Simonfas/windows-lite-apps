$ErrorActionPreference = 'Stop'
$target = Join-Path $env:LOCALAPPDATA 'Programs\PaintLite'
$exe = Join-Path $target 'PaintLite.exe'
$start = Join-Path ([Environment]::GetFolderPath('Programs')) 'PaintLite.lnk'
if (Test-Path -LiteralPath $exe) { Remove-Item -LiteralPath $exe -Force }
if (Test-Path -LiteralPath $start) { Remove-Item -LiteralPath $start -Force }
Write-Host 'PaintLite removed. Your documents and settings were preserved.'
