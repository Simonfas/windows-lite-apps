param(
    [int]$ProcessId = 0,
    [ValidateRange(5,600)][int]$Seconds = 30
)
$ErrorActionPreference = 'Stop'
if ($ProcessId -eq 0) {
    $expected = Join-Path $PSScriptRoot 'dist\Time.exe'
    $p = Get-Process -Name Time -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $expected } | Select-Object -First 1
    if (-not $p) { throw 'Start dist\Time.exe first, or supply -ProcessId from Task Manager.' }
    $ProcessId = $p.Id
}
$p = Get-Process -Id $ProcessId
Write-Host "Sampling $($p.ProcessName) (PID $ProcessId) for $Seconds seconds..."
$cpuStart = $p.CPU
$watch = [Diagnostics.Stopwatch]::StartNew()
$samples = @()
for ($i=0; $i -lt $Seconds; $i++) {
    Start-Sleep -Seconds 1
    $p = Get-Process -Id $ProcessId
    $samples += [pscustomobject]@{
        WorkingSet = $p.WorkingSet64 / 1MB
        PrivateBytes = $p.PrivateMemorySize64 / 1MB
        Threads = $p.Threads.Count
        Handles = $p.HandleCount
    }
}
$watch.Stop()
[pscustomobject]@{
    Process = $p.ProcessName
    PID = $ProcessId
    SampleSeconds = [math]::Round($watch.Elapsed.TotalSeconds,2)
    AvgWorkingSetMiB = [math]::Round(($samples.WorkingSet | Measure-Object -Average).Average,2)
    PeakSampledWorkingSetMiB = [math]::Round(($samples.WorkingSet | Measure-Object -Maximum).Maximum,2)
    AvgPrivateBytesMiB = [math]::Round(($samples.PrivateBytes | Measure-Object -Average).Average,2)
    AverageCPUPercentAllCores = [math]::Round((($p.CPU-$cpuStart)/$watch.Elapsed.TotalSeconds/[Environment]::ProcessorCount)*100,3)
    Threads = $p.Threads.Count
    Handles = $p.HandleCount
} | Format-List
