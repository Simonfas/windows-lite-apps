//! Windows OCR through the inbox Windows Runtime bridge, launched only on demand.
use std::{path::PathBuf,os::windows::process::CommandExt,process::Command,sync::mpsc};
const SCRIPT:&str=r#"
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
[void][Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime]
[void][Windows.Storage.FileAccessMode,Windows.Storage,ContentType=WindowsRuntime]
[void][Windows.Storage.Streams.IRandomAccessStreamWithContentType,Windows.Storage.Streams,ContentType=WindowsRuntime]
[void][Windows.Graphics.Imaging.BitmapDecoder,Windows.Graphics.Imaging,ContentType=WindowsRuntime]
[void][Windows.Graphics.Imaging.SoftwareBitmap,Windows.Graphics.Imaging,ContentType=WindowsRuntime]
[void][Windows.Graphics.Imaging.BitmapPixelFormat,Windows.Graphics.Imaging,ContentType=WindowsRuntime]
[void][Windows.Graphics.Imaging.BitmapAlphaMode,Windows.Graphics.Imaging,ContentType=WindowsRuntime]
[void][Windows.Media.Ocr.OcrEngine,Windows.Foundation,ContentType=WindowsRuntime]
[void][Windows.Media.Ocr.OcrResult,Windows.Foundation,ContentType=WindowsRuntime]
$method=[System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.IsGenericMethodDefinition -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' } | Select-Object -First 1
function Await($operation,[type]$type) { $task=$method.MakeGenericMethod($type).Invoke($null,@($operation)); $task.GetAwaiter().GetResult() }
$file=Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync($env:SNIP_OCR_INPUT)) ([Windows.Storage.StorageFile])
$stream=Await ($file.OpenReadAsync()) ([Windows.Storage.Streams.IRandomAccessStreamWithContentType])
$decoder=Await ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
$bitmap=Await ($decoder.GetSoftwareBitmapAsync([Windows.Graphics.Imaging.BitmapPixelFormat]::Bgra8,[Windows.Graphics.Imaging.BitmapAlphaMode]::Premultiplied)) ([Windows.Graphics.Imaging.SoftwareBitmap])
$engine=[Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
if ($null -eq $engine) { throw 'No Windows OCR language is installed.' }
$result=Await ($engine.RecognizeAsync($bitmap)) ([Windows.Media.Ocr.OcrResult])
[IO.File]::WriteAllText($env:SNIP_OCR_OUTPUT,$result.Text,[Text.UTF8Encoding]::new($false))
$bitmap.Dispose(); $stream.Dispose()
"#;
pub fn start(path:PathBuf)->mpsc::Receiver<Result<String,String>>{let (tx,rx)=mpsc::channel();std::thread::spawn(move||{let output=path.with_extension("txt");let exe=std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(||PathBuf::from(r"C:\Windows")).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");let r=Command::new(exe).args(["-NoLogo","-NoProfile","-NonInteractive","-Command",SCRIPT]).env("SNIP_OCR_INPUT",&path).env("SNIP_OCR_OUTPUT",&output).creation_flags(0x08000000).output();let result=match r{Ok(r) if r.status.success()=>std::fs::read_to_string(&output).map_err(|e|e.to_string()),Ok(r)=>Err(String::from_utf8_lossy(&r.stderr).chars().take(1200).collect()),Err(e)=>Err(e.to_string())};let _=std::fs::remove_file(path);let _=std::fs::remove_file(output);let _=tx.send(result);});rx}
