param([switch]$CompileOnly)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Set-Location -LiteralPath $PSScriptRoot
$CompileOnly = $CompileOnly -or ($env:MPL_COMPILE_ONLY -eq '1')
$target = 'x86_64-pc-windows-msvc'
$stamp = (Get-Date -Format 'yyyyMMdd-HHmmss-fff') + '-' + $PID
$script:LogPath = Join-Path $PSScriptRoot "build-$stamp.log"
$utf8 = New-Object System.Text.UTF8Encoding($false)
try { [IO.File]::WriteAllText($script:LogPath, '', $utf8) }
catch {
    $script:LogPath = Join-Path ([IO.Path]::GetTempPath()) "MediaPlayerLite-build-$stamp.log"
    [IO.File]::WriteAllText($script:LogPath, '', $utf8)
}
$script:LogWarning = $false
function Write-BuildLog([string]$Message) {
    Write-Host $Message
    # Never attach the log file to a native process's stdout/stderr. Each
    # append opens and closes its own handle. Logging failure is non-fatal.
    try { [IO.File]::AppendAllText($script:LogPath, $Message + [Environment]::NewLine, $utf8) }
    catch {
        if (!$script:LogWarning) {
            Write-Warning "Unable to append to $script:LogPath. Build continues; console output remains available."
            $script:LogWarning = $true
        }
    }
}
function Invoke-BuildCommand {
    param([string]$Exe, [string[]]$Arguments, [switch]$Capture)
    Write-BuildLog ('> ' + $Exe + ' ' + ($Arguments -join ' '))
    $oldPreference = $ErrorActionPreference
    $lines = New-Object 'System.Collections.Generic.List[string]'
    try {
        # Windows PowerShell represents native stderr as ErrorRecord objects.
        # Rust writes progress and warnings to stderr even on success.
        $ErrorActionPreference = 'Continue'
        & $Exe @Arguments 2>&1 | ForEach-Object {
            # ErrorRecord wrappers for native stderr may expose an empty
            # message as the literal type name RemoteException.
            $line = if ($_ -is [System.Management.Automation.ErrorRecord]) { $_.Exception.Message } else { [string]$_ }
            if ($null -eq $line) { $line = '' }
            Write-BuildLog $line
            if ($Capture) { $lines.Add($line) }
        }
        $code = $LASTEXITCODE
    } finally { $ErrorActionPreference = $oldPreference }
    if ($code -ne 0) { throw "$Exe exited with code $code." }
    if ($Capture) { return $lines.ToArray() }
}
function Import-MsvcEnvironment {
    if ($env:VSCMD_ARG_TGT_ARCH -eq 'x64' -and $env:WindowsSdkDir -and $env:LIB -and
        (Get-Command cl.exe -ErrorAction SilentlyContinue) -and
        (Get-Command link.exe -ErrorAction SilentlyContinue)) {
        Write-BuildLog 'Using existing x64 Visual Studio developer environment.'
        return
    }
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (!(Test-Path -LiteralPath $vswhere -PathType Leaf)) { throw 'Visual Studio Installer (vswhere.exe) not found. Install Desktop development with C++ and Windows SDK.' }
    $vsroot = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath | Select-Object -First 1
    if ($LASTEXITCODE -ne 0 -or !$vsroot) { throw 'Visual Studio x64 C++ Build Tools not found.' }
    $vcvars = Join-Path $vsroot 'VC\Auxiliary\Build\vcvarsall.bat'
    if (!(Test-Path -LiteralPath $vcvars -PathType Leaf)) { throw "Missing $vcvars" }
    # Initialize VS in a separate cmd process. Capture the environment in
    # memory, never using a redirected file handle across a batch CALL.
    $marker = '__MPL_ENV_' + [Guid]::NewGuid().ToString('N') + '__'
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $env:ComSpec
    $psi.Arguments = '/d /s /c "call "' + $vcvars + '" x64 && echo ' + $marker + ' && set"'
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $proc = [Diagnostics.Process]::Start($psi)
    try {
        $outTask = $proc.StandardOutput.ReadToEndAsync()
        $errTask = $proc.StandardError.ReadToEndAsync()
        $proc.WaitForExit()
        $output = $outTask.GetAwaiter().GetResult()
        $errors = $errTask.GetAwaiter().GetResult()
        $code = $proc.ExitCode
    } finally { $proc.Dispose() }
    $found = $false
    foreach ($line in ($output -split '\r?\n')) {
        if (!$found) {
            if ($line.Trim() -eq $marker) { $found = $true }
            elseif ($line) { Write-BuildLog $line }
            continue
        }
        # Do not log environment values: they can contain credentials.
        $eq = $line.IndexOf('=')
        if ($eq -gt 0) { [Environment]::SetEnvironmentVariable($line.Substring(0,$eq), $line.Substring($eq+1), 'Process') }
    }
    if ($errors) { Write-BuildLog $errors.TrimEnd() }
    if ($code -ne 0 -or !$found) { throw "Visual Studio environment initialization failed (exit $code)." }
}
function Get-RequiredTool([string]$Name) {
    $cmd = Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if (!$cmd) { throw "Required tool missing from PATH: $Name" }
    Write-BuildLog "$Name : $($cmd.Source)"
    return $cmd.Source
}
$result = 1
try {
    Write-BuildLog "Media Player Lite build started $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
    Write-BuildLog "Diagnostic log: $script:LogPath"
    Write-BuildLog '[1/5] Checking Windows x64 compiler and SDK...'
    Import-MsvcEnvironment
    $null = Get-RequiredTool 'cl.exe'
    $null = Get-RequiredTool 'link.exe'
    if (!$env:WindowsSdkDir -or !$env:LIB) { throw 'Windows SDK or MSVC library environment not available.' }
    if (!(Get-Command rc.exe -ErrorAction SilentlyContinue)) { Write-BuildLog 'WARNING: Windows resource compiler unavailable. Custom resources may be skipped.' }
    Write-BuildLog '[2/5] Checking Rust toolchain...'
    $cargoHome = Join-Path $env:USERPROFILE '.cargo\bin'
    if (Test-Path -LiteralPath (Join-Path $cargoHome 'cargo.exe')) { $env:PATH = "$cargoHome;$env:PATH" }
    $cargo = Get-RequiredTool 'cargo.exe'
    $rustc = Get-RequiredTool 'rustc.exe'
    Invoke-BuildCommand $cargo @('--version')
    Invoke-BuildCommand $rustc @('-vV')
    $rustup = Get-Command rustup.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($rustup) {
        $installed = @(Invoke-BuildCommand $rustup.Source @('target','list','--installed') -Capture)
        if ($installed -notcontains $target) { Invoke-BuildCommand $rustup.Source @('target','add',$target) }
    }
    $env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot 'target'
    $env:CARGO_TERM_COLOR = 'never'
    Write-BuildLog '[3/5] Checking all Windows Rust targets and running tests...'
    Invoke-BuildCommand $cargo @('check','--locked','--offline','--all-targets','--target',$target)
    Invoke-BuildCommand $cargo @('test','--locked','--offline','--target',$target)
    Write-BuildLog '[4/5] Building release executable...'
    Invoke-BuildCommand $cargo @('build','--locked','--offline','--release','--target',$target)
    $exe = Join-Path $env:CARGO_TARGET_DIR "$target\release\MediaPlayerLite.exe"
    if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Expected executable not found: $exe" }
    if ($CompileOnly) {
        Write-BuildLog '[5/5] Runtime packaging skipped by --compile-only.'
        Write-BuildLog "EXE: $exe"
    } else {
        Write-BuildLog '[5/5] Preparing LibVLC runtime...'
        Invoke-BuildCommand (Join-Path $PSHOME 'powershell.exe') @('-NoLogo','-NoProfile','-ExecutionPolicy','Bypass','-File',(Join-Path $PSScriptRoot 'package.ps1'))
        foreach ($file in @('dist\MediaPlayerLite.exe','dist\vlc\libvlc.dll','dist\vlc\libvlccore.dll')) {
            if (!(Test-Path -LiteralPath (Join-Path $PSScriptRoot $file) -PathType Leaf)) { throw "Missing packaged file: $file" }
        }
        Write-BuildLog "Ready: $(Join-Path $PSScriptRoot 'dist\MediaPlayerLite.exe')"
    }
    $result = 0
    Write-BuildLog 'BUILD SUCCESSFUL.'
} catch {
    Write-BuildLog "BUILD FAILED: $($_.Exception.Message)"
    if ($_.ScriptStackTrace) { Write-BuildLog $_.ScriptStackTrace }
} finally {
    # A previous build or a log viewer may keep build.log locked. It is
    # merely a convenience copy; the unique diagnostic log remains intact.
    try { Copy-Item -LiteralPath $script:LogPath -Destination (Join-Path $PSScriptRoot 'build.log') -Force -ErrorAction Stop }
    catch { Write-Warning 'Could not update build.log. Use the unique diagnostic log below.' }
    Write-Host "Full diagnostic log: $script:LogPath"
}
exit $result
