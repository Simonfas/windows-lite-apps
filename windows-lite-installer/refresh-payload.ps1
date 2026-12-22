# Copies the built release executables from the sibling app projects into
# this installer's payload folders, one folder per Windows edition and
# architecture (x64 and ARM64). Run this after rebuilding the apps, then
# rebuild the installers so the new payloads are embedded.
param(
    [string]$Root = (Split-Path -Parent $PSScriptRoot)
)

$ErrorActionPreference = 'Stop'
$targets = @{
    'x64'   = 'target\x86_64-pc-windows-msvc\release'
    'arm64' = 'target\aarch64-pc-windows-msvc\release'
}
$payloadFolders = @{
    'win10'       = @{ Arch = 'x64';   Edition = 'win10' }
    'win11'       = @{ Arch = 'x64';   Edition = 'win11' }
    'win10-arm64' = @{ Arch = 'arm64'; Edition = 'win10' }
    'win11-arm64' = @{ Arch = 'arm64'; Edition = 'win11' }
}
$both = @('win10', 'win11')
$apps = @(
    [pscustomobject]@{ Name = 'Notepad Lite';         Folder = 'NotepadLite';      Exe = 'NotepadLite.exe';      Project = 'notepad';         Output = 'NotepadLite.exe';      Editions = @('win11') },
    [pscustomobject]@{ Name = 'Notepad Lite 10';      Folder = 'NotepadLite10';    Exe = 'NotepadLite10.exe';    Project = 'NotepadLite10';   Output = 'NotepadLite10.exe';    Editions = @('win10') },
    [pscustomobject]@{ Name = 'Calculator';           Folder = 'Calculator';       Exe = 'Calculator.exe';       Project = 'calculator';      Output = 'Calculator.exe';       Editions = $both },
    [pscustomobject]@{ Name = 'PaintLite';            Folder = 'PaintLite';        Exe = 'PaintLite.exe';        Project = 'paint';           Output = 'paint_lite.exe';       Editions = $both },
    [pscustomobject]@{ Name = 'Photo Viewer Lite';    Folder = 'PhotoViewerLite';  Exe = 'PhotoViewerLite.exe';  Project = 'photoviewer';     Output = 'PhotoViewerLite.exe';  Editions = $both },
    [pscustomobject]@{ Name = 'Snipping Tool Lite';   Folder = 'SnippingToolLite'; Exe = 'SnippingToolLite.exe'; Project = 'SnippingTool';    Output = 'SnippingToolLite.exe'; Editions = $both },
    [pscustomobject]@{ Name = 'Sticky Notes Lite';    Folder = 'StickyNotesLite';  Exe = 'StickyNotesLite.exe';  Project = 'stickynotes';     Output = 'StickyNotesLite.exe';  Editions = $both },
    [pscustomobject]@{ Name = 'Time';                 Folder = 'Time';             Exe = 'Time.exe';             Project = 'time';            Output = 'Time.exe';             Editions = $both },
    [pscustomobject]@{ Name = 'Task Manager Lite';    Folder = 'TaskManagerLite';  Exe = 'TaskManagerLite.exe';  Project = 'taskmanager';     Output = 'TaskManagerLite.exe';  Editions = @('win11') },
    [pscustomobject]@{ Name = 'Task Manager Lite 10'; Folder = 'TaskManagerLite10';Exe = 'TaskManagerLite10.exe';Project = 'taskmanager-10';  Output = 'TaskManagerLite10.exe';Editions = @('win10') },
    [pscustomobject]@{ Name = 'File Explorer Lite';   Folder = 'FileExplorerLite'; Exe = 'FileExplorerLite.exe'; Project = 'fileexplorer';    Output = 'FileExplorerLite.exe'; Editions = $both },
    # x64 only: LibVLC 3.x has no ARM64 build, so the ARM64 installers embed the
    # x64 executable (run under emulation). The VLC runtime is downloaded at install time.
    [pscustomobject]@{ Name = 'Media Player Lite';    Folder = 'MediaPlayerLite';  Exe = 'MediaPlayerLite.exe';  Project = 'mediaplayer';     Output = 'MediaPlayerLite.exe';  Editions = $both; X64Only = $true }
)

# Validate every source first so a partial payload is never left behind.
$missing = @()
foreach ($app in $apps) {
    foreach ($arch in $targets.Keys | Sort-Object) {
        $sourceArch = if ($app.X64Only) { 'x64' } else { $arch }
        $source = Join-Path $Root "$($app.Project)\$($targets[$sourceArch])\$($app.Output)"
        if (-not (Test-Path -LiteralPath $source -PathType Leaf)) {
            $missing += $source
        }
    }
}
if ($missing.Count -gt 0) {
    throw ("Missing release executables. Build all apps in release mode for both x86_64-pc-windows-msvc and aarch64-pc-windows-msvc first:`n  " + ($missing -join "`n  "))
}

$payload = Join-Path $PSScriptRoot 'payload'
if (Test-Path -LiteralPath $payload) {
    Remove-Item -LiteralPath $payload -Recurse -Force
}
foreach ($folder in $payloadFolders.Keys) {
    New-Item -ItemType Directory -Path (Join-Path $payload $folder) | Out-Null
}

$cities = Join-Path $Root 'time\dist\cities.db'
$hasCities = Test-Path -LiteralPath $cities -PathType Leaf
if (-not $hasCities) {
    Write-Host '  Note: time\dist\cities.db was not found. Time will use its 35 built-in cities.'
}

$total = 0L
$counts = @{}
foreach ($folder in ($payloadFolders.Keys | Sort-Object)) {
    $counts[$folder] = 0
}
foreach ($app in $apps) {
    foreach ($arch in $targets.Keys | Sort-Object) {
        $sourceArch = if ($app.X64Only) { 'x64' } else { $arch }
        $source = Join-Path $Root "$($app.Project)\$($targets[$sourceArch])\$($app.Output)"
        foreach ($editionFolder in $payloadFolders.Keys | Sort-Object) {
            $meta = $payloadFolders[$editionFolder]
            if ($meta.Arch -ne $arch -or ($app.Editions -notcontains $meta.Edition)) { continue }
            $directory = Join-Path (Join-Path $payload $editionFolder) $app.Folder
            New-Item -ItemType Directory -Path $directory -Force | Out-Null
            $destination = Join-Path $directory $app.Exe
            Copy-Item -LiteralPath $source -Destination $destination
            $size = (Get-Item -LiteralPath $destination).Length
            $total += $size
            $counts[$editionFolder]++
            Write-Host ("  [{0}] {1,-20} {2,-22} {3,8:N0} KB" -f $editionFolder, $app.Name, $app.Exe, ($size / 1KB))
            if ($app.Folder -eq 'Time' -and $hasCities) {
                $citiesDestination = Join-Path $directory 'cities.db'
                Copy-Item -LiteralPath $cities -Destination $citiesDestination
                $citiesSize = (Get-Item -LiteralPath $citiesDestination).Length
                $total += $citiesSize
                Write-Host ("  [{0}] {1,-20} {2,-22} {3,8:N0} KB" -f $editionFolder, 'Time city database', 'cities.db', ($citiesSize / 1KB))
            }
        }
    }
}

$summary = ($counts.Keys | Sort-Object | ForEach-Object { "$_ has $($counts[$_]) apps" }) -join ', '
Write-Host ("Payload refreshed: {0}; {1:N2} MiB total embedded across the installers. Rebuild the installers." -f $summary, ($total / 1MB))
