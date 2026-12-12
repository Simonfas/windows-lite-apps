param([switch]$RegisterDist, [switch]$Unregister)
$ErrorActionPreference = 'Stop'
$exeName = 'NotepadLite.exe'
$displayName = 'Notepad Lite'
$progId = 'WindowsLiteApps.Notepad.Document'
$classes = 'Software\Classes'
$appKey = "$classes\Applications\$exeName"
$legacyAppKey = "$classes\Applications\WindowsLiteNotepad.exe"
$legacyAppPaths = "Software\Microsoft\Windows\CurrentVersion\App Paths\WindowsLiteNotepad.exe"
$progKey = "$classes\$progId"
$verbKey = "$classes\*\shell\WindowsLiteApps.Notepad.Open"
$appPaths = "Software\Microsoft\Windows\CurrentVersion\App Paths\$exeName"
$capabilities = 'Software\WindowsLiteApps\Notepad\Capabilities'
$registered = 'Software\RegisteredApplications'
$registeredName = 'Windows Lite Apps - Notepad'
# Advertise ordinary text/code types only, inside this application's own keys.
# All filenames remain supported by the editor's Open dialog.
$extensions = @(
    '.txt','.log','.md','.markdown','.ini','.cfg','.conf','.config','.env',
    '.gitignore','.gitattributes','.editorconfig','.json','.jsonc','.xml','.csv','.tsv','.yaml',
    '.yml','.toml','.sql','.css','.scss','.js','.jsx','.ts','.tsx',
    '.php','.py','.rs','.lua','.cs','.c','.h','.cpp','.hpp',
    '.java','.go','.rb','.swift','.kt','.kts','.gradle','.lock','.nfo',
    '.srt','.vtt','.gitmodules','.dockerignore','.npmrc','.prettierrc','.eslintrc','.htaccess','.properties',
    '.tex','.rst','.diff','.patch'
)
$hkcu = [Microsoft.Win32.Registry]::CurrentUser
function Set-RegistryString([string]$Path, [string]$Name, [string]$Value) {
    $key = $hkcu.CreateSubKey($Path)
    try { $key.SetValue($Name, $Value, [Microsoft.Win32.RegistryValueKind]::String) }
    finally { $key.Dispose() }
}
function Remove-RegistryValue([string]$Path, [string]$Name) {
    $key = $hkcu.OpenSubKey($Path, $true)
    if ($null -ne $key) {
        try { $key.DeleteValue($Name, $false) } finally { $key.Dispose() }
    }
}
function Notify-Shell {
    try {
        if (-not ('WindowsLiteApps.AssociationRefresh' -as [type])) {
            Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
namespace WindowsLiteApps {
    public static class AssociationRefresh {
        [DllImport("shell32.dll")]
        public static extern void SHChangeNotify(uint eventId, uint flags, IntPtr item1, IntPtr item2);
    }
}
'@
        }
        [WindowsLiteApps.AssociationRefresh]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
    } catch { Write-Warning 'Explorer notification failed. Reopen Explorer or sign out and back in if necessary.' }
}
if ($Unregister) {
    if ($RegisterDist) { throw 'Choose either -Unregister or -RegisterDist, not both.' }
    & (Join-Path $PSScriptRoot "repair-associations.ps1")
    Remove-RegistryValue $registered $registeredName
    foreach ($key in @($appKey, $legacyAppKey, $progKey, $verbKey, $appPaths, $legacyAppPaths, $capabilities)) { $hkcu.DeleteSubKeyTree($key, $false) }
    Notify-Shell
    Write-Host 'Notepad Lite registrations removed. Executable and documents have been retained.' -ForegroundColor Green
    return
}
$source = Join-Path $PSScriptRoot "dist\$exeName"
if (-not (Test-Path -LiteralPath $source -PathType Leaf)) { throw "Build the application first: $source was not found." }
$source = (Resolve-Path -LiteralPath $source).ProviderPath
if ($RegisterDist) {
    $exe = $source
} else {
    $installDir = Join-Path $env:LOCALAPPDATA 'Programs\WindowsLiteApps\Notepad'
    New-Item -ItemType Directory -Force -Path $installDir | Out-Null
    $exe = Join-Path $installDir $exeName
    # Do not stop a running editor or risk losing unsaved documents.
    if ($source -ne $exe) {
        try { Copy-Item -LiteralPath $source -Destination $exe -Force }
        catch { throw "Could not install Notepad Lite. Close the installed app and run install.bat again. $($_.Exception.Message)" }
    }
}
# Remove old extension registrations before writing new app-only entries.
& (Join-Path $PSScriptRoot "repair-associations.ps1")
$command = '"{0}" "%1"' -f $exe
$icon = '"{0}",0' -f $exe
# Per-user shell registration, never touch Microsoft's Notepad.exe identity.
Set-RegistryString $appKey 'FriendlyAppName' $displayName
Remove-RegistryValue $appKey 'NoOpenWith'
# SupportedTypes is application-local; never create HKCU Software\Classes\.ext keys.
$hkcu.DeleteSubKeyTree("$appKey\SupportedTypes", $false)
Set-RegistryString "$appKey\DefaultIcon" '' $icon
Set-RegistryString "$appKey\shell\open\command" '' $command
Set-RegistryString $progKey '' 'Notepad Lite document'
Set-RegistryString "$progKey\DefaultIcon" '' $icon
Set-RegistryString "$progKey\shell\open\command" '' $command
Set-RegistryString $appPaths '' $exe
Set-RegistryString $appPaths 'Path' (Split-Path -Parent $exe)
Set-RegistryString $capabilities 'ApplicationName' $displayName
Set-RegistryString $capabilities 'ApplicationDescription' 'Lightweight Rust text editor for Windows.'
Set-RegistryString $capabilities 'ApplicationIcon' $icon
# Remove only our own obsolete capability values, keeping the ProgID alive for
# users who explicitly selected it as their default.
$key = $hkcu.OpenSubKey("$capabilities\FileAssociations", $true)
if ($null -ne $key) {
    try { foreach ($name in $key.GetValueNames()) { if ($name -notin $extensions -and $key.GetValue($name) -eq $progId) { $key.DeleteValue($name, $false) } } }
    finally { $key.Dispose() }
}
foreach ($extension in $extensions) {
    Set-RegistryString "$appKey\SupportedTypes" $extension ''
    Set-RegistryString "$capabilities\FileAssociations" $extension $progId
}
Set-RegistryString $registered $registeredName $capabilities
# Confirm the exact command was written before reporting success.
$key = $hkcu.OpenSubKey("$appKey\shell\open\command")
try { if ($null -eq $key -or $key.GetValue('') -cne $command) { throw 'Application registration verification failed.' } }
finally { if ($null -ne $key) { $key.Dispose() } }
# Retain a compatibility alias for users who selected the previous executable
# identity as a default handler. Do not edit protected UserChoice entries.
$legacy = $hkcu.OpenSubKey($legacyAppKey)
if ($null -ne $legacy) {
    $legacy.Dispose()
    Set-RegistryString "$legacyAppKey\shell\open\command" '' $command
    Set-RegistryString "$legacyAppKey\DefaultIcon" '' $icon
    Set-RegistryString $legacyAppKey 'NoOpenWith' ''
}
$legacy = $hkcu.OpenSubKey($legacyAppPaths)
if ($null -ne $legacy) {
    $legacy.Dispose()
    Set-RegistryString $legacyAppPaths '' $exe
    Set-RegistryString $legacyAppPaths 'Path' (Split-Path -Parent $exe)
}
Notify-Shell
Write-Host "Registered Notepad Lite: $exe" -ForegroundColor Green
Write-Host 'Right-click a file > Open with > Choose another app > Notepad Lite.'
Write-Host 'For any other filename, open it from Notepad Lite or browse to its executable in Open with.'
Write-Host 'Existing default apps have not been changed.'
