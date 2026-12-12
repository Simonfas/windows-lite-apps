# Remove only the registrations created by Notepad Lite 1.2.4/1.2.5.
# No file operations on Desktop, no UserChoice edits, no HKLM changes.
$ErrorActionPreference = 'Stop'
$hkcu = [Microsoft.Win32.Registry]::CurrentUser
$hklm = [Microsoft.Win32.Registry]::LocalMachine
$classes = 'Software\Classes'
$progId = 'WindowsLiteApps.Notepad.Document'
$capFile = 'Software\WindowsLiteApps\Notepad\Capabilities\FileAssociations'
$extensions = @(
    '.txt','.log','.md','.markdown','.rtf','.ini','.cfg','.conf','.config',
    '.env','.gitignore','.gitattributes','.editorconfig','.json','.jsonc',
    '.xml','.csv','.tsv','.yaml','.yml','.toml','.sql','.html','.htm','.css',
    '.scss','.js','.jsx','.ts','.tsx','.php','.py','.rs','.lua','.cs','.c',
    '.h','.cpp','.hpp','.java','.go','.rb','.swift','.kt','.kts','.bat',
    '.cmd','.ps1','.psm1','.psd1','.sh','.zsh','.bash','.sln','.csproj',
    '.vcxproj','.props','.targets','.gradle','.lock','.nfo','.srt','.vtt',
    '.reg','.url','.gitmodules','.dockerignore','.npmrc','.prettierrc',
    '.eslintrc','.htaccess','.properties','.tex','.rst','.diff','.patch'
)
$backupDir = Join-Path $env:LOCALAPPDATA ('WindowsLiteApps\Notepad\RegistryBackups\' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '-' + [Guid]::NewGuid().ToString('N').Substring(0,8))
New-Item -ItemType Directory -Path $backupDir -Force | Out-Null
function Backup-Key([string]$Path, [string]$Name) {
    & reg.exe export "HKCU\$Path" (Join-Path $backupDir "$Name.reg") /y | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "Registry backup failed for $Path. That key has not been changed." }
}
function Remove-EmptyKey([string]$Path) {
    $k = $hkcu.OpenSubKey($Path)
    if ($null -eq $k) { return }
    try { $empty = ($k.ValueCount -eq 0 -and $k.SubKeyCount -eq 0) }
    finally { $k.Dispose() }
    # Nonrecursive: do not remove a key with children.
    if ($empty) { $hkcu.DeleteSubKey($Path, $false) }
}
$count = 0
foreach ($extension in $extensions) {
    $root = "$classes\$extension"
    $p = "$root\OpenWithProgids"
    $key = $hkcu.OpenSubKey($p)
    if ($null -eq $key) { continue }
    try { $owned = ($key.GetValueNames() -contains $progId) -and ($key.GetValueKind($progId) -eq [Microsoft.Win32.RegistryValueKind]::String) -and ($key.GetValue($progId) -ceq '') }
    finally { $key.Dispose() }
    if (-not $owned) { continue }
    Backup-Key $root ('extension-' + $extension.TrimStart('.'))
    $key = $hkcu.OpenSubKey($p, $true)
    if ($null -ne $key) {
        try {
            if (($key.GetValueNames() -contains $progId) -and ($key.GetValueKind($progId) -eq [Microsoft.Win32.RegistryValueKind]::String) -and ($key.GetValue($progId) -ceq '')) { $key.DeleteValue($progId, $false); $count++ }
        } finally { $key.Dispose() }
    }
    Remove-EmptyKey $p
    Remove-EmptyKey $root
}
# Also remove the app's own wildcard context-menu verb; never delete the wildcard tree.
$verb = "$classes\*\shell\WindowsLiteApps.Notepad.Open"
$key = $hkcu.OpenSubKey($verb)
if ($null -ne $key) {
    $key.Dispose()
    Backup-Key $verb 'legacy-context-menu'
    $hkcu.DeleteSubKeyTree($verb, $false)
    Remove-EmptyKey "$classes\*\shell"
    Remove-EmptyKey "$classes\*"
}
# Remove only our own registration of .url from the app's capabilities.
$key = $hkcu.OpenSubKey($capFile)
if ($null -ne $key) {
    try { $ownsUrl = ($key.GetValue('.url') -eq $progId) }
    finally { $key.Dispose() }
    if ($ownsUrl) {
        Backup-Key $capFile 'old-capabilities'
        $key = $hkcu.OpenSubKey($capFile, $true)
        try { if ($key.GetValue('.url') -eq $progId) { $key.DeleteValue('.url', $false) } }
        finally { $key.Dispose() }
    }
}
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
} catch { Write-Warning 'Explorer notification failed. Sign out and sign back in to refresh.' }
function Get-DefaultValue($Hive, [string]$Path) {
    $k = $Hive.OpenSubKey($Path)
    if ($null -eq $k) { return '(missing)' }
    try { return $k.GetValue('', '(missing)') } finally { $k.Dispose() }
}
$choice = $hkcu.OpenSubKey('Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.url\UserChoice')
$selected = '(none)'
if ($null -ne $choice) { try { $selected = $choice.GetValue('ProgId', '(none)') } finally { $choice.Dispose() } }
$machine = Get-DefaultValue $hklm "$classes\.url"
$effective = Get-DefaultValue ([Microsoft.Win32.Registry]::ClassesRoot) '.url'
Write-Host "Removed $count legacy OpenWithProgids entries."
Write-Host "Registry backups: $backupDir"
Write-Host "Machine .url association: $machine"
Write-Host "Merged .url association: $effective"
Write-Host "UserChoice .url: $selected"
if ($selected -in @($progId, 'Applications\NotepadLite.exe', 'Applications\WindowsLiteNotepad.exe') -or $effective -eq '(missing)' -or $effective -eq $progId -or $effective -eq '') {
    Write-Warning 'A .url association still needs attention. Open Settings > Apps > Default apps, search for .url and select the Windows Internet Shortcut handler if offered. Do not edit UserChoice or rename files. If not offered, save this output for further diagnosis.'
}
Write-Host 'No documents or shortcuts were modified. Sign out and back in if icons are still blank.' -ForegroundColor Green
