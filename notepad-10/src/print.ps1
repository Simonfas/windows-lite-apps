param([string]$Path,[string]$Mode,[double]$FontSize=16)
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
$ErrorActionPreference='Stop'
$doc=New-Object System.Drawing.Printing.PrintDocument
$stateDir=Join-Path $env:APPDATA 'WindowsLiteApps\Notepad10'
$stateFile=Join-Path $stateDir 'print-settings.json'
try {
 if(Test-Path $stateFile){$s=Get-Content $stateFile -Raw | ConvertFrom-Json;$doc.DefaultPageSettings.Margins=New-Object System.Drawing.Printing.Margins($s.Left,$s.Right,$s.Top,$s.Bottom);$doc.DefaultPageSettings.Landscape=[bool]$s.Landscape}
 if($Mode -eq 'setup'){
  $dialog=New-Object System.Windows.Forms.PageSetupDialog;$dialog.Document=$doc
  if($dialog.ShowDialog() -eq 'OK'){New-Item $stateDir -ItemType Directory -Force | Out-Null;$m=$doc.DefaultPageSettings.Margins;@{Left=$m.Left;Right=$m.Right;Top=$m.Top;Bottom=$m.Bottom;Landscape=$doc.DefaultPageSettings.Landscape}|ConvertTo-Json|Set-Content $stateFile};$dialog.Dispose();return
 }
 $script:remaining=[IO.File]::ReadAllText($Path)
 $font=New-Object System.Drawing.Font('Segoe UI',([single]($FontSize*0.75)))
 $doc.add_PrintPage({param($sender,$e)
  $chars=0;$lines=0;$size=[Drawing.SizeF]::new($e.MarginBounds.Width,$e.MarginBounds.Height)
  $format=[Drawing.StringFormat]::GenericTypographic
  [void]$e.Graphics.MeasureString($script:remaining,$font,$size,$format,[ref]$chars,[ref]$lines)
  if($chars -le 0){$e.HasMorePages=$false;return}
  $rect=[Drawing.RectangleF]::new($e.MarginBounds.X,$e.MarginBounds.Y,$e.MarginBounds.Width,$e.MarginBounds.Height)
  $e.Graphics.DrawString($script:remaining.Substring(0,$chars),$font,[Drawing.Brushes]::Black,$rect,$format)
  $script:remaining=$script:remaining.Substring($chars);$e.HasMorePages=$script:remaining.Length -gt 0
 })
 $dlg=New-Object System.Windows.Forms.PrintDialog;$dlg.Document=$doc;$dlg.UseEXDialog=$true
 if($dlg.ShowDialog() -eq 'OK'){$doc.Print()};$dlg.Dispose();$font.Dispose()
} catch {[System.Windows.Forms.MessageBox]::Show($_.Exception.Message,'Notepad Lite 10')} finally {$doc.Dispose();Remove-Item -LiteralPath $Path -ErrorAction SilentlyContinue}
