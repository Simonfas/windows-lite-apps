# Builds the release executables of all sibling apps for ARM64 Windows
# (aarch64-pc-windows-msvc) so refresh-payload.ps1 can copy them into
# payload\win10-arm64 and payload\win11-arm64.
#
# Requires the ARM64 MSVC build tools and Windows SDK ARM64 libraries, normally
# installed with the Visual Studio Installer (for example
# "MSVC v143 - VS 2022 C++ ARM64/ARM64EC build tools"). An extracted toolchain
# can be supplied instead with WLI_ARM64_LINK_DIR and WLI_ARM64_LIB.
param(
    [string]$Root = (Split-Path -Parent $PSScriptRoot),
    [string]$RustTarget = 'aarch64-pc-windows-msvc'
)

$ErrorActionPreference = 'Stop'
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path -LiteralPath $cargo)) {
    $cargo = (Get-Command cargo.exe -ErrorAction SilentlyContinue).Source
}
if (-not $cargo) { throw 'cargo.exe was not found. Install Rust from https://rustup.rs/.' }

function Find-VsInstall {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path -LiteralPath $vswhere)) { return $null }
    $path = & $vswhere -latest -products * -property installationPath 2>$null | Select-Object -First 1
    if ($path -and (Test-Path -LiteralPath $path)) { return $path }
    return $null
}

$linkDir = $env:WLI_ARM64_LINK_DIR
$extraArmLibs = @()
if ($env:WLI_ARM64_LIB) {
    $extraArmLibs = @($env:WLI_ARM64_LIB -split ';' | Where-Object { $_ })
}

$vsRoot = Find-VsInstall
$vsVersionDir = $null
$vsX64Lib = $null
$vsInclude = $null
if ($vsRoot) {
    $msvcRoot = Join-Path $vsRoot 'VC\Tools\MSVC'
    if (Test-Path -LiteralPath $msvcRoot) {
        $versions = @(Get-ChildItem -LiteralPath $msvcRoot -Directory | Sort-Object Name -Descending)
        if (-not $linkDir) {
            foreach ($version in $versions) {
                $candidate = Join-Path $version.FullName 'bin\Hostx64\arm64'
                if (Test-Path -LiteralPath (Join-Path $candidate 'link.exe')) {
                    $linkDir = $candidate
                    $vsVersionDir = $version.FullName
                    break
                }
            }
        }
        foreach ($version in $versions) {
            if (-not $vsX64Lib -and (Test-Path -LiteralPath (Join-Path $version.FullName 'lib\x64\msvcrt.lib'))) {
                $vsX64Lib = Join-Path $version.FullName 'lib\x64'
            }
            if (-not $vsInclude -and (Test-Path -LiteralPath (Join-Path $version.FullName 'include'))) {
                $vsInclude = Join-Path $version.FullName 'include'
            }
        }
    }
}
if (-not $linkDir -or -not (Test-Path -LiteralPath (Join-Path $linkDir 'link.exe'))) {
    throw 'ARM64 MSVC build tools were not found. Install the ARM64 build tools component in Visual Studio Installer, or set WLI_ARM64_LINK_DIR and WLI_ARM64_LIB to an extracted ARM64 toolchain.'
}

$sdkRoot = 'C:\Program Files (x86)\Windows Kits\10'
$sdkVersion = $null
$sdkLibRoot = Join-Path $sdkRoot 'Lib'
if (Test-Path -LiteralPath $sdkLibRoot) {
    $sdkVersion = Get-ChildItem -LiteralPath $sdkLibRoot -Directory |
        Where-Object {
            (Test-Path -LiteralPath (Join-Path $_.FullName 'um\arm64\kernel32.lib')) -and
            (Test-Path -LiteralPath (Join-Path $_.FullName 'ucrt\arm64\ucrt.lib'))
        } |
        Sort-Object Name -Descending |
        Select-Object -First 1 -ExpandProperty Name
}
if (-not $sdkVersion) {
    throw 'Windows SDK ARM64 libraries were not found. Install the Windows SDK ARM64 component in Visual Studio Installer.'
}
$sdkLib = Join-Path $sdkLibRoot $sdkVersion
$sdkIncludeRoot = Join-Path $sdkRoot "Include\$sdkVersion"
$sdkBin = Join-Path $sdkRoot "bin\$sdkVersion\x64"
if (-not (Test-Path -LiteralPath (Join-Path $sdkBin 'rc.exe'))) {
    throw "rc.exe was not found in $sdkBin."
}

$armLibs = New-Object System.Collections.Generic.List[string]
foreach ($dir in $extraArmLibs) { $armLibs.Add($dir) }
if ($vsVersionDir) {
    foreach ($candidate in @((Join-Path $vsVersionDir 'lib\arm64'), (Join-Path $vsVersionDir 'lib\onecore\arm64'))) {
        if (-not $extraArmLibs -and (Test-Path -LiteralPath (Join-Path $candidate 'msvcrt.lib'))) {
            $armLibs.Add($candidate)
        }
    }
}

$env:PATH = "$(Split-Path -Parent $cargo);$linkDir;$sdkBin;$env:PATH"
$libParts = @()
$libParts += $armLibs
$libParts += (Join-Path $sdkLib 'um\arm64')
$libParts += (Join-Path $sdkLib 'ucrt\arm64')
if ($vsX64Lib) { $libParts += $vsX64Lib }
$libParts += (Join-Path $sdkLib 'um\x64')
$libParts += (Join-Path $sdkLib 'ucrt\x64')
$env:LIB = ($libParts | Where-Object { $_ -and (Test-Path -LiteralPath $_) }) -join ';'

$includeParts = @(
    (Join-Path $sdkIncludeRoot 'um'),
    (Join-Path $sdkIncludeRoot 'shared'),
    (Join-Path $sdkIncludeRoot 'ucrt'),
    (Join-Path $sdkIncludeRoot 'winrt')
)
if ($vsInclude) { $includeParts += $vsInclude }
if ($env:INCLUDE) { $includeParts += $env:INCLUDE -split ';' }
$env:INCLUDE = ($includeParts | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -Unique) -join ';'

$apps = @(
    [pscustomobject]@{ Name = 'Notepad Lite';         Project = 'notepad';       Bin = 'NotepadLite' },
    [pscustomobject]@{ Name = 'Notepad Lite 10';      Project = 'NotepadLite10'; Bin = 'NotepadLite10' },
    [pscustomobject]@{ Name = 'Calculator';           Project = 'calculator';    Bin = 'Calculator' },
    [pscustomobject]@{ Name = 'PaintLite';            Project = 'paint';         Bin = 'paint_lite' },
    [pscustomobject]@{ Name = 'Photo Viewer Lite';    Project = 'photoviewer';   Bin = 'PhotoViewerLite' },
    [pscustomobject]@{ Name = 'Snipping Tool Lite';   Project = 'SnippingTool';  Bin = 'SnippingToolLite' },
    [pscustomobject]@{ Name = 'Sticky Notes Lite';    Project = 'stickynotes';   Bin = 'StickyNotesLite' },
    [pscustomobject]@{ Name = 'Time';                 Project = 'time';          Bin = 'Time' },
    [pscustomobject]@{ Name = 'Task Manager Lite';    Project = 'taskmanager';   Bin = 'TaskManagerLite' },
    [pscustomobject]@{ Name = 'Task Manager Lite 10'; Project = 'taskmanager-10';Bin = 'TaskManagerLite10' },
    [pscustomobject]@{ Name = 'File Explorer Lite';   Project = 'fileexplorer';  Bin = 'FileExplorerLite' }
)

& $cargo --version | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'cargo.exe could not be started.' }

$previousErrorAction = $ErrorActionPreference
$ErrorActionPreference = 'Continue'
try {
    foreach ($app in $apps) {
        $projectDir = Join-Path $Root $app.Project
        if (-not (Test-Path -LiteralPath (Join-Path $projectDir 'Cargo.toml'))) {
            throw "Project folder not found: $projectDir"
        }
        Write-Host "Building $($app.Name) for $RustTarget..."
        Push-Location -LiteralPath $projectDir
        try {
            & $cargo build --release --locked --target $RustTarget --bin $app.Bin
            $code = $LASTEXITCODE
        } finally {
            Pop-Location
        }
        if ($code -ne 0) {
            throw "Building $($app.Name) for $RustTarget failed (exit code $code)."
        }
        $output = Join-Path $projectDir "target\$RustTarget\release\$($app.Bin).exe"
        if (-not (Test-Path -LiteralPath $output)) {
            throw "Expected output was not created: $output"
        }
        $bytes = [IO.File]::ReadAllBytes($output)
        $peOffset = [BitConverter]::ToInt32($bytes, 0x3C)
        $machine = [BitConverter]::ToUInt16($bytes, $peOffset + 4)
        if ($machine -ne 0xAA64) {
            throw "$output is not an ARM64 executable (machine 0x$('{0:X4}' -f $machine))."
        }
        Write-Host ("  OK {0} ({1:N0} KB, ARM64)" -f $output, ($bytes.Length / 1KB))
    }
} finally {
    $ErrorActionPreference = $previousErrorAction
}

Write-Host "ARM64 app builds complete. Run .\refresh-payload.ps1 and then .\build.bat." -ForegroundColor Green
