$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Set-Location -LiteralPath $PSScriptRoot
$version = '3.0.24'
$name = "vlc-$version-win64.zip"
$url = "https://download.videolan.org/videolan/vlc/$version/win64/$name"
$cache = Join-Path $PSScriptRoot '.cache'
$vendor = Join-Path $PSScriptRoot 'vendor\vlc'
$archive = Join-Path $cache $name
$dist = Join-Path $PSScriptRoot 'dist'
$runtime = Join-Path $dist 'vlc'
$exe = Join-Path $PSScriptRoot 'target\x86_64-pc-windows-msvc\release\MediaPlayerLite.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Build the Rust executable first.' }
function Test-Runtime($p) {
 if (!$p) { return $false }
  (Test-Path (Join-Path $p 'libvlc.dll') -PathType Leaf) -and (Test-Path (Join-Path $p 'libvlccore.dll') -PathType Leaf) -and (Test-Path (Join-Path $p 'plugins\codec') -PathType Container) }
if (Test-Runtime $vendor) {
    Write-Host 'Using manually provided LibVLC 3.x x64 runtime from vendor\vlc.'
    $source = $vendor
} else {
    New-Item -ItemType Directory -Force -Path $cache | Out-Null
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    $checksum = Join-Path $cache "$name.sha256"
    if (!(Test-Path $checksum)) {
        Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256" -OutFile "$checksum.partial"
        Move-Item -LiteralPath "$checksum.partial" -Destination $checksum -Force
    }
    $raw = Get-Content -LiteralPath $checksum -Raw
    if ($raw -notmatch '(?i)\b[0-9a-f]{64}\b') { Remove-Item -LiteralPath $checksum -Force; throw 'Invalid official VLC SHA-256 response. Retry the build.' }
    $expected = $Matches[0].ToUpperInvariant()
    if ((Test-Path $archive) -and ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $expected)) { Remove-Item -LiteralPath $archive -Force }
    if (!(Test-Path $archive)) {
        Write-Host "Downloading official VLC $version x64 archive (~83 MB)..."
        $tmp = "$archive.partial"
        Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $tmp
        if ((Get-FileHash $tmp -Algorithm SHA256).Hash -ne $expected) { Remove-Item -LiteralPath $tmp -Force; throw 'VLC archive SHA-256 mismatch.' }
        Move-Item -LiteralPath $tmp -Destination $archive -Force
    }
    $unpack = Join-Path $cache "unpacked-$version"
    if (Test-Path $unpack) { Remove-Item -LiteralPath $unpack -Recurse -Force }
    Expand-Archive -LiteralPath $archive -DestinationPath $unpack -Force
    $source = Get-ChildItem -LiteralPath $unpack -Directory | Where-Object { Test-Runtime $_.FullName } | Select-Object -First 1 -ExpandProperty FullName
    if (!$source -and (Test-Runtime $unpack)) { $source = $unpack }
    if (!$source) { throw 'VLC archive has an unexpected layout.' }
}
New-Item -ItemType Directory -Force -Path $dist | Out-Null
if (Test-Path $runtime) { Remove-Item -LiteralPath $runtime -Force -Recurse }
New-Item -ItemType Directory -Force -Path $runtime | Out-Null
Get-ChildItem -LiteralPath $source -File -Filter '*.dll' | Copy-Item -Destination $runtime
Copy-Item -LiteralPath (Join-Path $source 'plugins') -Destination $runtime -Recurse
foreach ($folder in @('locale','lua')) { $p=Join-Path $source $folder; if (Test-Path $p) { Copy-Item -LiteralPath $p -Destination $runtime -Recurse } }
Get-ChildItem -LiteralPath $source -File | Where-Object { $_.Name -match '^(COPYING|LICENSE|AUTHORS|THANKS|NOTICE|README)' } | Copy-Item -Destination $runtime
if (!(Test-Runtime $runtime)) { throw 'Packaged runtime is incomplete.' }
Copy-Item -LiteralPath $exe -Destination (Join-Path $dist 'MediaPlayerLite.exe') -Force
Copy-Item -LiteralPath 'README.md' -Destination $dist -Force
Copy-Item -LiteralPath 'THIRD-PARTY.md' -Destination $dist -Force
Copy-Item -LiteralPath 'TESTING.md' -Destination $dist -Force
Write-Host 'Portable distribution created. Keep the vlc folder beside the EXE.'
