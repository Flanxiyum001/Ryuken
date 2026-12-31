# Uses Ryuken on a real Windows desktop, with a mouse and a keyboard, and checks what happened.
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force smoke | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class Win {
  public struct R { public int L, T, Rt, B; }
  delegate bool Each(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each f, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, int d, IntPtr e);
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(long p);
  [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
  static Win() { SetProcessDPIAware(); }
  public static string Class(IntPtr h) { var s = new StringBuilder(99); GetClassNameW(h, s, 99); return s.ToString(); }
  public static string At(int x, int y) { return Class(WindowFromPoint(((long)y << 32) | (uint)x)); }
  public static R[] Find(string c) { var o = new List<R>(); EnumWindows((h, l) => { if (Class(h) == c) { R r; GetWindowRect(h, out r); o.Add(r); } return true; }, IntPtr.Zero); return o.ToArray(); }
  public static void Move(int x, int y) { SetCursorPos(x, y); }
  public static void Down() { mouse_event(2, 0, 0, 0, IntPtr.Zero); }
  public static void Up() { mouse_event(4, 0, 0, 0, IntPtr.Zero); }
}
'@
$script:bad = @()
function Check($what, $ok) { "$(if ($ok) { 'ok  ' } else { 'FAIL' }) $what"; if (-not $ok) { $script:bad += $what } }
function Shot($name) {
  $b = [Windows.Forms.SystemInformation]::VirtualScreen
  $img = New-Object Drawing.Bitmap $b.Width, $b.Height
  $g = [Drawing.Graphics]::FromImage($img)
  $g.CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size)
  $img.Save("$PWD/smoke/$name.png")
  $img
}
function Tap($x, $y) { [Win]::Move($x, $y); Start-Sleep -Milliseconds 200; [Win]::Down(); Start-Sleep -Milliseconds 80; [Win]::Up(); Start-Sleep -Milliseconds 400 }
function Settings { Get-Content "$env:APPDATA/Ryuken/settings.json" -Raw -Encoding utf8 | ConvertFrom-Json }
# How much of the top edge of the screen is this colour?
function Top($img, $r, $g, $b) { $n = 0; foreach ($i in 1..40) { $p = $img.GetPixel([int]($img.Width * $i / 41), 6); if ([Math]::Abs($p.R - $r) + [Math]::Abs($p.G - $g) + [Math]::Abs($p.B - $b) -lt 30) { $n++ } }; $n }
$exe = "$PWD/target/release/ryuken.exe"
function Launch($n) { Start-Process $exe -ArgumentList '--hidden' -PassThru -RedirectStandardError "smoke/$n.log" }

(New-Object -ComObject Shell.Application).MinimizeAll()
Start-Sleep 1
$before = Shot 'before'
foreach ($n in 'api.open-meteo.com', 'geocoding-api.open-meteo.com') {
  "try ${n}: $(curl.exe -sS -o NUL -w '%{http_code}' "https://$n/v1/forecast?latitude=1&longitude=1" 2>&1)"
  $tcp = [Net.Sockets.TcpClient]::new($n, 443)
  $ssl = [Net.Security.SslStream]::new($tcp.GetStream(), $false, { param($o, $cert, $chain, $err) foreach ($e in $chain.ChainElements) { Write-Host "try   $($e.Certificate.Subject) < $($e.Certificate.Issuer) $($e.ChainElementStatus.Status)" }; Write-Host "try   $err"; $true })
  try { $ssl.AuthenticateAsClient($n); "try   $($ssl.SslProtocol) $($ssl.NegotiatedCipherSuite)" } catch { "try   $_" }
}
$app = Launch 'app'
Start-Sleep 7
[Win]::Move(700, 500)
$desk = Shot 'desktop'
Check 'the wallpaper is attached' (Select-String smoke/app.log -Pattern 'attached: (raised|worker|progman)' -Quiet)
$n = Top $desk 156 196 178
Check "the wallpaper is visible ($n of 40)" ($n -ge 10)

# What it costs, on a machine with no graphics card and other work going on.
$app.Refresh(); $c = $app.TotalProcessorTime.TotalSeconds; Start-Sleep 5; $app.Refresh()
'cost: {0:n0}% of one core of {1}, {2:n0} MB private, {3:n0} MB working set, exe {4:n1} MB' -f (($app.TotalProcessorTime.TotalSeconds - $c) * 20), $env:NUMBER_OF_PROCESSORS, ($app.PrivateMemorySize64 / 1MB), ($app.WorkingSet64 / 1MB), ((Get-Item $exe).Length / 1MB)

# The task list is the only tall widget in this look. Type into it.
$w = [Win]::Find('RyukenWidget')
Check "four widgets ($($w.Count))" ($w.Count -eq 4)
$t = $w | Where-Object { ($_.B - $_.T) -gt ($_.Rt - $_.L) } | Select-Object -First 1
$tw = $t.Rt - $t.L; $th = $t.B - $t.T
"tasks at $($t.L),$($t.T) size ${tw}x$th over $([Win]::At($t.L + $tw * 0.3, $t.T + $th * 0.9))"
Tap ($t.L + $tw * 0.3) ($t.T + $th * 0.905)
[Windows.Forms.SendKeys]::SendWait('Buy film{ENTER}')
Start-Sleep 1
[void](Shot 'typed')
$tasks = (Settings).widgets | Where-Object kind -eq 'tasks'
Check 'typing adds a task' ($tasks.options.tasks.text -contains 'Buy film')
# Drag it by its heading.
$x = [int]($t.L + $tw * 0.5); $y = [int]($t.T + $th * 0.05)
[Win]::Move($x, $y); Start-Sleep -Milliseconds 200; [Win]::Down()
foreach ($i in 1..10) { [Win]::Move($x - 12 * $i, $y); Start-Sleep -Milliseconds 25 }
[Win]::Up(); Start-Sleep 1
$t2 = [Win]::Find('RyukenWidget') | Where-Object { ($_.B - $_.T) -gt ($_.Rt - $_.L) } | Select-Object -First 1
Check "dragging moves a widget ($($t.L) to $($t2.L))" (($t.L - $t2.L) -gt 80)

# Weather is the wide one at the top right. Look a city up and pick the first answer.
$c = [Win]::Find('RyukenWidget') | Sort-Object { $_.L - $_.T } | Select-Object -Last 1
$cx = $c.L + ($c.Rt - $c.L) * 0.25; $cy = $c.T + ($c.B - $c.T) * 0.56
Tap $cx $cy
[Windows.Forms.SendKeys]::SendWait('Lisbon{ENTER}')
Start-Sleep 3
[void](Shot 'cities')
Tap $cx $cy
Start-Sleep 3
[void](Shot 'weather')
Check "a city can be looked up ($((Settings).city.name))" ((Settings).city.name -like 'Lisbo*')

# The hub, opened the way a second double-click on the icon would.
Start-Process $exe
Start-Sleep 5
[void](Shot 'hub')
$h = [Win]::Find('RyukenHub')[0]
$hw = $h.Rt - $h.L; $hh = $h.B - $h.T
$z = [Math]::Min([Math]::Min(1, $hw / 1000), $hh / 640)
function Hub($x, $y) { Tap ([int]($h.L + $x * $z)) ([int]($h.T + $y * $z)) }
$over = @(foreach ($i in 1..9) { foreach ($j in 1..9) { [Win]::At($h.L + $hw * $i / 10, $h.T + $hh * $j / 10) } }) | Where-Object { $_ -ne 'RyukenHub' }
Check "the hub is in front ($($over.Count) spots covered)" (-not $over)
$W = $hw / $z; $H2 = $hh / $z
Hub ($W - 200) 300                                  # a folded panel
Start-Sleep 2
[void](Shot 'hub-scene')
Hub ($W - 130) ($H2 - 112)                          # Set as wallpaper
Start-Sleep 1
Check "a scene can be chosen ($((Settings).scene))" ((Settings).scene -ne 'ryu')
Hub 410 30                                          # Desktop
Start-Sleep 1
# Hiding the icons is the first switch; its row starts under two paragraphs, so look for the big button by colour below it.
$mw = [Math]::Min(($W - 112) * 0.6, ($H2 - 120) * 1.6)
$bx = 24 + $mw + 48 + 20
$img = Shot 'hub-desktop'; $by = 0
for ($y = $H2 - 90; $y -gt 200; $y -= 6) { $p = $img.GetPixel([int]($h.L + $bx * $z), [int]($h.T + $y * $z)); $q = $img.GetPixel([int]($h.L + ($W - 20) * $z), [int]($h.T + $y * $z)); if ([Math]::Abs($p.R - $q.R) + [Math]::Abs($p.G - $q.G) + [Math]::Abs($p.B - $q.B) -gt 60) { $by = $y - 12; break } }
Hub ($bx + 60) $by
Start-Sleep 2
$hidden = (Get-ItemProperty 'HKCU:/Software/Microsoft/Windows/CurrentVersion/Explorer/Advanced').HideIcons
[void](Shot 'cleared')
Check "clear the desktop hides the icons (HideIcons=$hidden)" ($hidden -eq 1)
Hub ($bx + 60) $by
Start-Sleep 2
$hidden = (Get-ItemProperty 'HKCU:/Software/Microsoft/Windows/CurrentVersion/Explorer/Advanced').HideIcons
Check "and brings them back (HideIcons=$hidden)" ($hidden -eq 0)
Tap ($h.Rt - 24 * $z) ($h.T + 24 * $z)              # close
Start-Sleep 1
Check 'the hub closes and the app stays' (([Win]::Find('RyukenHub').Count -eq 0) -and -not $app.HasExited)
Start-Sleep 1
$app.Refresh()
'after the hub: {0:n0} MB private, {1:n0} MB working set' -f ($app.PrivateMemorySize64 / 1MB), ($app.WorkingSet64 / 1MB)

Start-Process $exe -ArgumentList '--quit' -Wait
Check 'it quits when asked' ($app.WaitForExit(6000))
Start-Sleep 2
$after = Shot 'after'
$same = 0; foreach ($i in 1..40) { $p = $before.GetPixel($before.Width * $i / 41, 6); $q = $after.GetPixel($after.Width * $i / 41, 6); if ([Math]::Abs($p.R - $q.R) + [Math]::Abs($p.G - $q.G) + [Math]::Abs($p.B - $q.B) -lt 9) { $same++ } }
Check "the old wallpaper comes back ($same of 40)" ($same -ge 36)

# A video of your own.
$s = Settings; $s.scene = 'custom'; $s.custom = "$PWD\scripts\loop.mp4"
[IO.File]::WriteAllText("$env:APPDATA/Ryuken/settings.json", ($s | ConvertTo-Json -Depth 9))
$app = Launch 'video'
Start-Sleep 7
$n = Top (Shot 'video') 255 0 200
Check "a video plays as the wallpaper ($n of 40)" ($n -ge 10)
Start-Process $exe -ArgumentList '--quit' -Wait
[void]$app.WaitForExit(6000)

Remove-Item smoke/probe.png -ErrorAction SilentlyContinue
Get-Content smoke/app.log, smoke/video.log
if (Test-Path "$env:APPDATA/Ryuken/crash.log") { Get-Content "$env:APPDATA/Ryuken/crash.log"; $script:bad += 'it crashed' }
if ($script:bad) { throw "Failed: $($script:bad -join '; ')" }
