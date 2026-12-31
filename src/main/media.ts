/** Reads the Windows media session (Spotify, browsers, anything) through one long-lived PowerShell. */
import { spawn, type ChildProcess } from 'node:child_process'
import type { MediaInfo } from '../shared/types'

const SCRIPT = `
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTask=([System.WindowsRuntimeSystemExtensions].GetMethods()|?{$_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation\`1'})[0]
function Await($op,$type){$t=$asTask.MakeGenericMethod($type).Invoke($null,@($op));[void]$t.Wait(3000);$t.Result}
[void][Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager,Windows.Media.Control,ContentType=WindowsRuntime]
$mgr=Await ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
while($true){
 if(-not (Get-Process -Id $env:RYUKEN_PID -ErrorAction SilentlyContinue)){exit}
 $o='null'
 try{$s=$mgr.GetCurrentSession();if($s){
  $p=Await ($s.TryGetMediaPropertiesAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties])
  $o=@{title=$p.Title;artist=$p.Artist;playing=($s.GetPlaybackInfo().PlaybackStatus.ToString() -eq 'Playing');app=$s.SourceAppUserModelId}|ConvertTo-Json -Compress
 }}catch{}
 [Console]::WriteLine($o);Start-Sleep -Milliseconds 1500
}`

let child: ChildProcess | null = null
let latest: MediaInfo | null = null
let failed = false

export function currentMedia(): MediaInfo | null {
  if (!child && !failed && process.platform === 'win32') start()
  return latest
}

function start() {
  const encoded = Buffer.from(SCRIPT, 'utf16le').toString('base64')
  child = spawn('powershell.exe', ['-NoProfile', '-NonInteractive', '-EncodedCommand', encoded], {
    windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, RYUKEN_PID: String(process.pid) },
  })
  let rest = '', err = ''
  child.stdout!.setEncoding('utf8').on('data', (d: string) => {
    const lines = (rest + d).split('\n')
    rest = lines.pop()!
    for (const l of lines) try { latest = JSON.parse(l) } catch { /* a partial line; the next one is whole */ }
  })
  child.stderr!.on('data', (d) => { err = (err + d).slice(-800) })
  child.on('error', () => { failed = true; child = null })
  child.on('exit', (code) => {
    // Do not loop on a machine where this cannot work.
    if (code) { failed = true; console.warn('[media] stopped:', err) }
    child = null; latest = null
  })
}
export const stopMedia = () => { child?.kill(); child = null }
