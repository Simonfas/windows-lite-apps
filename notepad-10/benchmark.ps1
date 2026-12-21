param([int]$ProcessId = 0, [int]$Seconds = 15)
$ErrorActionPreference = 'Stop'
if ($Seconds -lt 3) { throw 'Measure for at least 3 seconds.' }
if ($ProcessId -eq 0) {
    $all = @(Get-Process NotepadLite10 -ErrorAction SilentlyContinue)
    if ($all.Count -ne 1) { throw 'Open only the Notepad Lite 10 executable you want to measure, or use -ProcessId <PID> from Task Manager.' }
    $ProcessId = $all[0].Id
}
$p = Get-Process -Id $ProcessId
Write-Host "Measuring $($p.ProcessName) (PID $ProcessId). Leave it idle and do not type."
Start-Sleep -Seconds 3
$p.Refresh()
$startCpu = $p.TotalProcessorTime.TotalSeconds
$clock = [Diagnostics.Stopwatch]::StartNew()
$samples = @()
for ($i=0; $i -lt $Seconds; $i++) {
    Start-Sleep -Seconds 1
    $p.Refresh()
    $samples += [pscustomobject]@{
        WorkingSetMiB = $p.WorkingSet64 / 1MB
        PrivateBytesMiB = $p.PrivateMemorySize64 / 1MB
        Threads = $p.Threads.Count
        Handles = $p.HandleCount
    }
}
$clock.Stop()
$p.Refresh()
[pscustomobject]@{
    Process = $p.ProcessName
    PID = $ProcessId
    AverageCpuPercent = [math]::Round(100 * ($p.TotalProcessorTime.TotalSeconds - $startCpu) / $clock.Elapsed.TotalSeconds / [Environment]::ProcessorCount, 3)
    AverageWorkingSetMiB = [math]::Round(($samples | Measure-Object WorkingSetMiB -Average).Average, 2)
    AveragePrivateBytesMiB = [math]::Round(($samples | Measure-Object PrivateBytesMiB -Average).Average, 2)
    AverageThreads = [math]::Round(($samples | Measure-Object Threads -Average).Average, 1)
    AverageHandles = [math]::Round(($samples | Measure-Object Handles -Average).Average, 1)
} | Format-List
Write-Host 'Working set and private bytes are different metrics from Task Manager active private working set. Compare the same metric and document set across both builds.'
