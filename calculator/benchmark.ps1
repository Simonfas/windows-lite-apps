param(
    [string]$Exe = (Join-Path $PSScriptRoot 'dist\Calculator.exe'),
    [int]$Samples = 10,
    [int]$WarmupSeconds = 3,
    [switch]$CompareWindowsCalculator
)
$ErrorActionPreference = 'Stop'
if ($Samples -lt 2 -or $WarmupSeconds -lt 0) { throw 'Samples must be >= 2 and warmup must be >= 0.' }
if (!(Test-Path -LiteralPath $Exe -PathType Leaf)) { throw "Build Calculator first: $Exe" }
function Get-PrivateWorkingSetMB([int]$ProcessId) {
    try {
        $entry = Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess = $ProcessId" -ErrorAction Stop | Select-Object -First 1
        if ($entry -and $null -ne $entry.WorkingSetPrivate) { return [math]::Round($entry.WorkingSetPrivate / 1MB, 2) }
    } catch { }
    return $null
}
function Measure-App([System.Diagnostics.Process]$Process, [string]$Label) {
    $Process.Refresh()
    $firstCpu = $Process.TotalProcessorTime.TotalSeconds
    $timer = [System.Diagnostics.Stopwatch]::StartNew()
    $rows = @()
    for ($i=0; $i -lt $Samples; $i++) {
        Start-Sleep -Seconds 1
        $Process.Refresh()
        if ($Process.HasExited) { throw "$Label exited during benchmark." }
        $rows += [pscustomobject]@{
            WorkingSet = $Process.WorkingSet64 / 1MB
            PrivateBytes = $Process.PrivateMemorySize64 / 1MB
            Threads = $Process.Threads.Count
            Handles = $Process.HandleCount
        }
    }
    $elapsed = $timer.Elapsed.TotalSeconds
    $lastCpu = $Process.TotalProcessorTime.TotalSeconds
    [pscustomobject]@{
        App = $Label
        PID = $Process.Id
        AverageWorkingSetMiB = [math]::Round(($rows.WorkingSet | Measure-Object -Average).Average,2)
        PrivateWorkingSetMiB = Get-PrivateWorkingSetMB $Process.Id
        AveragePrivateBytesMiB = [math]::Round(($rows.PrivateBytes | Measure-Object -Average).Average,2)
        PeakWorkingSetMiB = [math]::Round($Process.PeakWorkingSet64 / 1MB,2)
        MaxThreads = ($rows.Threads | Measure-Object -Maximum).Maximum
        MaxHandles = ($rows.Handles | Measure-Object -Maximum).Maximum
        IdleCPUPercent = [math]::Round((($lastCpu-$firstCpu)/$elapsed/[Environment]::ProcessorCount)*100,4)
        CPUMilliseconds = [math]::Round(($lastCpu-$firstCpu)*1000,2)
    }
}
$process = Start-Process -FilePath (Resolve-Path -LiteralPath $Exe).Path -PassThru
try {
    Start-Sleep -Seconds $WarmupSeconds
    $results = @(Measure-App $process 'Calculator 2.1 native')
    if ($CompareWindowsCalculator) {
        $other = Get-Process -Name CalculatorApp -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
        if ($other) { $results += Measure-App $other 'Windows Calculator' }
        else { Write-Warning 'Open Windows Calculator in Standard mode before running with -CompareWindowsCalculator.' }
    }
    $results | Format-List
    $results | Export-Csv -NoTypeInformation -Encoding UTF8 (Join-Path $PSScriptRoot 'benchmark-results.csv')
    Write-Host 'Saved benchmark-results.csv. Compare the same memory metric and window size.'
} finally {
    $process.Refresh()
    if (!$process.HasExited) { [void]$process.CloseMainWindow() }
}
