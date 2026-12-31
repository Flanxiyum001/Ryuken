/** The few Windows calls Electron does not make for us. Everything here is a no-op elsewhere. */
import { createRequire } from 'node:module'
import { execFile } from 'node:child_process'
import type { BrowserWindow, Rectangle } from 'electron'
import type { CleanDesktop } from '../shared/types'

export const isWindows = process.platform === 'win32'
type Fn = (...a: unknown[]) => any
type Hwnd = bigint | number

const WM_COMMAND = 0x111, TOGGLE_ICONS = 0x7402, SPAWN_WORKER = 0x052c
const GWL_STYLE = -16, GWL_EXSTYLE = -20, GWLP_HWNDPARENT = -8
const WS_CHILD = 0x40000000, WS_POPUP = 0x80000000, WS_EX_LAYERED = 0x80000, WS_EX_NOREDIRECTIONBITMAP = 0x200000
const SWP_NOSIZE = 1, SWP_NOMOVE = 2, SWP_NOACTIVATE = 0x10, SWP_SHOWWINDOW = 0x40, HWND_BOTTOM = 1

let api: ReturnType<typeof load> | null = null

function load() {
  const koffi = createRequire(__filename)('koffi')
  const user = koffi.load('user32.dll'), shell = koffi.load('shell32.dll')
  const RECT = koffi.struct('RECT', { left: 'long', top: 'long', right: 'long', bottom: 'long' })
  const APPBARDATA = koffi.struct('APPBARDATA', { cbSize: 'uint32', hWnd: 'intptr', uCallbackMessage: 'uint32', uEdge: 'uint32', rc: RECT, lParam: 'intptr' })
  const u = (sig: string) => user.func(sig) as Fn
  return {
    appBarSize: koffi.sizeof(APPBARDATA) as number,
    FindWindowW: u('intptr __stdcall FindWindowW(str16 cls, str16 name)'),
    FindWindowExW: u('intptr __stdcall FindWindowExW(intptr parent, intptr after, str16 cls, str16 name)'),
    SendMessageTimeoutW: u('intptr __stdcall SendMessageTimeoutW(intptr h, uint32 msg, uintptr w, intptr l, uint32 flags, uint32 ms, void *out)'),
    BroadcastText: u('intptr __stdcall SendMessageTimeoutW(intptr h, uint32 msg, uintptr w, str16 l, uint32 flags, uint32 ms, void *out)'),
    SetParent: u('intptr __stdcall SetParent(intptr child, intptr parent)'),
    SetWindowPos: u('bool __stdcall SetWindowPos(intptr h, intptr after, int x, int y, int cx, int cy, uint32 flags)'),
    GetWindowLongPtrW: u('intptr __stdcall GetWindowLongPtrW(intptr h, int i)'),
    SetWindowLongPtrW: u('intptr __stdcall SetWindowLongPtrW(intptr h, int i, intptr v)'),
    SetLayeredWindowAttributes: u('bool __stdcall SetLayeredWindowAttributes(intptr h, uint32 key, uint8 alpha, uint32 flags)'),
    GetSystemMetrics: u('int __stdcall GetSystemMetrics(int i)'),
    GetForegroundWindow: u('intptr __stdcall GetForegroundWindow()'),
    GetWindowRect: u('bool __stdcall GetWindowRect(intptr h, _Out_ RECT *r)'),
    GetClassNameW: u('int __stdcall GetClassNameW(intptr h, _Out_ uint16_t *buf, int n)'),
    IsWindowVisible: u('bool __stdcall IsWindowVisible(intptr h)'),
    IsWindow: u('bool __stdcall IsWindow(intptr h)'),
    GetAsyncKeyState: u('short __stdcall GetAsyncKeyState(int k)'),
    keybd_event: u('void __stdcall keybd_event(uint8 vk, uint8 scan, uint32 flags, uintptr extra)'),
    SystemParametersInfoW: u('bool __stdcall SystemParametersInfoW(uint32 a, uint32 b, void *c, uint32 f)'),
    SHAppBarMessage: shell.func('uintptr __stdcall SHAppBarMessage(uint32 msg, _Inout_ APPBARDATA *d)') as Fn,
  }
}
const w = () => (api ??= load())
const handle = (win: BrowserWindow): bigint => win.getNativeWindowHandle().readBigInt64LE(0)
const className = (h: Hwnd) => {
  const buf = new Uint16Array(256), n = w().GetClassNameW(h, buf, 256)
  return String.fromCharCode(...buf.subarray(0, n))
}

/** The window that holds the desktop icons. It hangs off Progman, or off a WorkerW once one has been spawned. */
function iconHost(): { view: Hwnd; parent: Hwnd } | null {
  const progman = w().FindWindowW('Progman', null)
  let view = w().FindWindowExW(progman, 0, 'SHELLDLL_DefView', null)
  if (view) return { view, parent: progman }
  for (let h = w().FindWindowExW(0, 0, 'WorkerW', null); h; h = w().FindWindowExW(0, h, 'WorkerW', null)) {
    view = w().FindWindowExW(h, 0, 'SHELLDLL_DefView', null)
    if (view) return { view, parent: h }
  }
  return null
}

/** Put a window behind the desktop icons. Returns the layout it found, for the log. */
export function attachToDesktop(win: BrowserWindow, bounds: Rectangle): string {
  if (!isWindows) return 'not windows'
  const a = w(), h = handle(win), progman = a.FindWindowW('Progman', null)
  if (!progman) throw new Error('The Windows desktop is not running (no Progman window).')
  a.SendMessageTimeoutW(progman, SPAWN_WORKER, 0xd, 0, 0, 1000, null)
  a.SendMessageTimeoutW(progman, SPAWN_WORKER, 0xd, 1, 0, 1000, null)

  const host = iconHost()
  // Windows 11 24H2 composes the desktop inside Progman itself; before that, a spare WorkerW sits behind the icons.
  const raised = (Number(a.GetWindowLongPtrW(progman, GWL_EXSTYLE)) & WS_EX_NOREDIRECTIONBITMAP) !== 0
  const x = bounds.x - a.GetSystemMetrics(76), y = bounds.y - a.GetSystemMetrics(77)
  const style = Number(a.GetWindowLongPtrW(h, GWL_STYLE)) >>> 0
  a.SetWindowLongPtrW(h, GWL_STYLE, ((style & ~WS_POPUP) | WS_CHILD) >>> 0)

  if (raised && host) {
    a.SetWindowLongPtrW(h, GWL_EXSTYLE, Number(a.GetWindowLongPtrW(h, GWL_EXSTYLE)) | WS_EX_LAYERED)
    a.SetLayeredWindowAttributes(h, 0, 255, 2)
    a.SetParent(h, progman)
    a.SetWindowPos(h, host.view, x, y, bounds.width, bounds.height, SWP_NOACTIVATE | SWP_SHOWWINDOW)
    const worker = a.FindWindowExW(progman, 0, 'WorkerW', null)
    if (worker) a.SetWindowPos(worker, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)
    return 'raised'
  }
  const worker = host && host.parent !== progman ? a.FindWindowExW(0, host.parent, 'WorkerW', null) : 0
  a.SetParent(h, worker || progman)
  a.SetWindowPos(h, worker ? 0 : HWND_BOTTOM, x, y, bounds.width, bounds.height, SWP_NOACTIVATE | SWP_SHOWWINDOW)
  return worker ? 'worker' : 'progman'
}

/** Explorer restarting takes our wallpaper window down with it. */
export const isAlive = (win: BrowserWindow) => !win.isDestroyed() && (!isWindows || !!w().IsWindow(handle(win)))

/** Keep the widgets on the desktop: under every app, and still there after Win+D. */
export function pinToBottom(win: BrowserWindow) {
  if (!isWindows) return
  const h = handle(win), host = iconHost()
  if (host) w().SetWindowLongPtrW(h, GWLP_HWNDPARENT, host.parent)
  w().SetWindowPos(h, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)
}

const SHELL_CLASSES = new Set(['Progman', 'WorkerW', 'Shell_TrayWnd', 'Shell_SecondaryTrayWnd', 'Windows.UI.Core.CoreWindow', 'XamlExplorerHostIslandWindow'])

/** True when the window in front covers this whole area, whether maximised or full screen. */
export function isCovered(area: Rectangle): boolean {
  if (!isWindows) return false
  const front = w().GetForegroundWindow()
  if (!front || SHELL_CLASSES.has(className(front))) return false
  const r = { left: 0, top: 0, right: 0, bottom: 0 }
  if (!w().GetWindowRect(front, r)) return false
  return r.left <= area.x + 2 && r.top <= area.y + 2 && r.right >= area.x + area.width - 2 && r.bottom >= area.y + area.height - 2
}

let wasDown = false
/** Reports a click once, and only when it lands on the desktop. */
export function desktopClick(): boolean {
  if (!isWindows) return false
  const down = (w().GetAsyncKeyState(1) & 0x8000) !== 0
  const fresh = down && !wasDown
  wasDown = down
  return fresh && ['Progman', 'WorkerW'].includes(className(w().GetForegroundWindow()))
}

export function mediaKey(key: 'play' | 'next' | 'prev') {
  if (!isWindows) return
  const vk = { play: 0xb3, next: 0xb0, prev: 0xb1 }[key]
  w().keybd_event(vk, 0, 1, 0)
  w().keybd_event(vk, 0, 3, 0)
}

/** Ask Windows to repaint the user's original wallpaper after we leave. */
export function restoreWallpaper() {
  if (isWindows) w().SystemParametersInfoW(0x14, 0, null, 0)
}

const THEME = 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize'
const reg = (...args: string[]) =>
  new Promise<string>((ok, no) => execFile('reg.exe', args, { windowsHide: true }, (e, out) => (e ? no(e) : ok(out))))

const appBar = (lParam = 0) => ({ cbSize: w().appBarSize, hWnd: w().FindWindowW('Shell_TrayWnd', null), uCallbackMessage: 0, uEdge: 0, rc: { left: 0, top: 0, right: 0, bottom: 0 }, lParam })
const iconsHidden = () => {
  const host = iconHost()
  const list = host && w().FindWindowExW(host.view, 0, 'SysListView32', null)
  return list ? !w().IsWindowVisible(list) : false
}

export async function getClean(): Promise<CleanDesktop | null> {
  if (!isWindows) return null
  const theme = await reg('query', THEME, '/v', 'AppsUseLightTheme').catch(() => '0x1')
  return {
    hideIcons: iconsHidden(),
    hideTaskbar: (Number(w().SHAppBarMessage(4, appBar())) & 1) === 1,
    darkMode: /0x0\b/.test(theme),
  }
}

export async function setClean(patch: Partial<CleanDesktop>): Promise<CleanDesktop | null> {
  if (!isWindows) return null
  if (patch.hideIcons !== undefined && patch.hideIcons !== iconsHidden()) {
    const host = iconHost()
    if (host) w().SendMessageTimeoutW(host.view, WM_COMMAND, TOGGLE_ICONS, 0, 0, 1000, null)
  }
  if (patch.hideTaskbar !== undefined) w().SHAppBarMessage(10, appBar(patch.hideTaskbar ? 1 : 0))
  if (patch.darkMode !== undefined) {
    const v = patch.darkMode ? '0' : '1'
    for (const name of ['AppsUseLightTheme', 'SystemUsesLightTheme']) await reg('add', THEME, '/v', name, '/t', 'REG_DWORD', '/d', v, '/f')
    w().BroadcastText(0xffff, 0x1a, 0, 'ImmersiveColorSet', 2, 1000, null)
  }
  return { ...(await getClean())!, ...patch }
}
