# Use Cargo's reported artifact path instead of assuming a target-directory layout.
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$exe = $null
cargo build --locked --release --target x86_64-pc-windows-msvc --message-format=json-render-diagnostics | ForEach-Object {
    $line = $_
    try { $message = $line | ConvertFrom-Json -ErrorAction Stop } catch { Write-Host $line; return }
    if ($message.reason -eq 'compiler-artifact' -and $message.target.name -eq 'Time' -and $message.target.kind -contains 'bin' -and $message.executable) {
        $exe = $message.executable
    } elseif ($message.reason -eq 'compiler-message' -and $message.message.rendered) {
        Write-Host $message.message.rendered -NoNewline
    }
}
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
if (-not $exe -or -not (Test-Path -LiteralPath $exe -PathType Leaf)) {
    Write-Error 'Cargo did not report an existing Time.exe release artifact.'
    exit 1
}
$dist = Join-Path $PSScriptRoot 'dist'
New-Item -ItemType Directory -Force -Path $dist | Out-Null
Copy-Item -LiteralPath $exe -Destination (Join-Path $dist 'Time.exe') -Force
exit 0
