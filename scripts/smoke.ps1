# Starts the packaged app on a real Windows desktop, photographs it, and checks the wallpaper is really there.
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force smoke | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
function Shot($name) {
  $b = [Windows.Forms.SystemInformation]::VirtualScreen
  $img = New-Object Drawing.Bitmap $b.Width, $b.Height
  $g = [Drawing.Graphics]::FromImage($img)
  $g.CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size)
  $img.Save("$PWD/smoke/$name.png")
  $img
}
(New-Object -ComObject Shell.Application).MinimizeAll()
Start-Sleep 2
[void](Shot 'before')
$exe = "$PWD/dist/win-unpacked/Ryuken.exe"
$flags = '--enable-unsafe-swiftshader', '--enable-logging'
$app = Start-Process $exe -ArgumentList ($flags + '--hidden') -PassThru -RedirectStandardOutput smoke/out.log -RedirectStandardError smoke/err.log
Start-Sleep 20
$desk = Shot 'desktop'
Start-Process $exe -ArgumentList $flags
Start-Sleep 15
[void](Shot 'hub')
$alive = -not $app.HasExited
Get-Process Ryuken -ErrorAction SilentlyContinue | Stop-Process -Force
Get-Content smoke/out.log, smoke/err.log | Select-Object -Last 40
if (-not $alive) { throw 'Ryuken exited early' }
if (-not (Select-String -Path smoke/out.log -Pattern '\[wallpaper\] display')) { throw 'The wallpaper never attached' }
# Celadon sky, sampled across the top of the screen.
$hits = 0
foreach ($i in 1..40) {
  $p = $desk.GetPixel([int]($desk.Width * $i / 41), 6)
  if ([Math]::Abs($p.R - 156) + [Math]::Abs($p.G - 196) + [Math]::Abs($p.B - 178) -lt 24) { $hits++ }
}
"Wallpaper pixels found: $hits of 40"
if ($hits -lt 10) { throw 'The wallpaper is attached but not visible' }
