# Download official public datasets and generate the offline world-clock index.
param([switch]$Refresh)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$cache = Join-Path $PSScriptRoot 'city-data'
$dist = Join-Path $PSScriptRoot 'dist'
$db = Join-Path $dist 'cities.db'
if ((Test-Path -LiteralPath $db -PathType Leaf) -and -not $Refresh) { Write-Host 'Using existing offline city database.'; exit 0 }
New-Item -ItemType Directory -Force -Path $cache,$dist | Out-Null
function Get-Data([string]$Url,[string]$File) {
    $dest = Join-Path $cache $File
    if ((Test-Path -LiteralPath $dest -PathType Leaf) -and -not $Refresh) { return $dest }
    $tmp = "$dest.download"
    Write-Host "Downloading $File ..."
    try {
        & curl.exe --fail --location --retry 3 --output $tmp $Url
        if ($LASTEXITCODE -ne 0) { throw "Download failed: $Url" }
        Move-Item -LiteralPath $tmp -Destination $dest -Force
    } finally { if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Force } }
    return $dest
}
$archive = Get-Data 'https://download.geonames.org/export/dump/allCountries.zip' 'allCountries.zip'
$zones = Get-Data 'https://raw.githubusercontent.com/unicode-org/cldr/main/common/supplemental/windowsZones.xml' 'windowsZones.xml'
$backward = Get-Data 'https://data.iana.org/time-zones/tzdb/backward' 'backward'
$countries = Get-Data 'https://download.geonames.org/export/dump/countryInfo.txt' 'countryInfo.txt'
$regions = Get-Data 'https://download.geonames.org/export/dump/admin1CodesASCII.txt' 'admin1CodesASCII.txt'
$pending = "$db.building"
if (Test-Path -LiteralPath $pending) { Remove-Item -LiteralPath $pending -Force }
try {
    Add-Type -Path (Join-Path $PSScriptRoot 'tools\BuildCities.cs') -ReferencedAssemblies @('System.dll','System.Xml.dll','System.IO.Compression.dll','System.IO.Compression.FileSystem.dll')
    [BuildCities]::Run($archive,$zones,$backward,$countries,$regions,$pending)
    Move-Item -LiteralPath $pending -Destination $db -Force
} finally { if (Test-Path -LiteralPath $pending) { Remove-Item -LiteralPath $pending -Force } }
Write-Host "Offline city database ready: $db"
