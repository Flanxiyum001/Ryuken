import { app, BrowserWindow, Tray, Menu, nativeImage, ipcMain, dialog, protocol, screen, powerMonitor, globalShortcut, session, desktopCapturer, shell } from 'electron'
import { join, basename, extname } from 'node:path'
import { createReadStream, existsSync, mkdirSync, readFileSync, renameSync, statSync, writeFileSync } from 'node:fs'
import { Readable } from 'node:stream'
import type { Op, State } from '../shared/types'
import { reduce, restore } from '../shared/state'
import { nextScene } from '../shared/scenes'
import { fetchWeather, searchCity } from '../shared/weather'
import * as win32 from './win32'
import { currentMedia, stopMedia } from './media'
import { stats } from './stats'

const startHidden = process.argv.includes('--hidden')
const MIME: Record<string, string> = {
  '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.png': 'image/png', '.webp': 'image/webp', '.gif': 'image/gif', '.bmp': 'image/bmp', '.avif': 'image/avif',
  '.mp4': 'video/mp4', '.webm': 'video/webm', '.m4v': 'video/mp4', '.mov': 'video/quicktime',
}
const VIDEO = ['mp4', 'webm', 'm4v', 'mov'], IMAGE = ['jpg', 'jpeg', 'png', 'webp', 'gif', 'bmp', 'avif']

protocol.registerSchemesAsPrivileged([{ scheme: 'ryuken-file', privileges: { standard: true, secure: true, stream: true, supportFetchAPI: true } }])

let state: State
let hub: BrowserWindow | null = null
let overlay: BrowserWindow | null = null
let walls: { win: BrowserWindow; displayId: number; playing: boolean | null }[] = []
let tray: Tray | null = null
let quitting = false

// ---- State on disk

const file = () => join(app.getPath('userData'), 'state.json')
let saveTimer: NodeJS.Timeout | null = null
function save() {
  saveTimer = null
  mkdirSync(app.getPath('userData'), { recursive: true })
  writeFileSync(file() + '.tmp', JSON.stringify(state, null, 1))
  renameSync(file() + '.tmp', file())
}
function read(): State {
  try { return restore(JSON.parse(readFileSync(file(), 'utf8'))) } catch { return restore(null) }
}

const everyone = () => [hub, overlay, ...walls.map((x) => x.win)].filter((x): x is BrowserWindow => !!x && !x.isDestroyed())

function dispatch(op: Op) {
  const before = state
  state = reduce(state, op)
  for (const x of everyone()) x.webContents.send('state', state)
  saveTimer ??= setTimeout(save, 400)
  if (before.wallpaperOn !== state.wallpaperOn) syncWalls()
  if (before.widgetsOn !== state.widgetsOn) syncOverlay()
  if (before.settings.autostart !== state.settings.autostart) app.setLoginItemSettings({ openAtLogin: state.settings.autostart, args: ['--hidden'] })
  if (before.paused !== state.paused || before.wallpaperOn !== state.wallpaperOn || before.widgetsOn !== state.widgetsOn) buildTray()
  updatePlaying()
}

// ---- Windows

const webPreferences = () => ({ preload: join(__dirname, '../preload/index.cjs'), sandbox: true, contextIsolation: true, backgroundThrottling: false })

function open(win: BrowserWindow, page: 'hub' | 'wallpaper' | 'overlay') {
  win.webContents.setWindowOpenHandler(({ url }) => { if (url.startsWith('https://')) void shell.openExternal(url); return { action: 'deny' } })
  win.webContents.on('will-navigate', (e) => e.preventDefault())
  if (process.env.ELECTRON_RENDERER_URL) void win.loadURL(`${process.env.ELECTRON_RENDERER_URL}/${page}.html`)
  else void win.loadFile(join(__dirname, `../renderer/${page}.html`))
}

function openHub() {
  if (hub && !hub.isDestroyed()) { hub.show(); if (hub.isMinimized()) hub.restore(); hub.focus(); return }
  hub = new BrowserWindow({ width: 1240, height: 800, minWidth: 980, minHeight: 640, frame: false, show: false, title: 'Ryuken', icon: icon(), webPreferences: webPreferences() })
  hub.once('ready-to-show', () => hub?.show())
  hub.on('closed', () => { hub = null })
  open(hub, 'hub')
}

function syncWalls() {
  for (const x of walls) if (!x.win.isDestroyed()) x.win.destroy()
  walls = []
  if (!state.wallpaperOn) { win32.restoreWallpaper(); return }
  if (!win32.isWindows && !process.env.RYUKEN_WINDOWED) return
  for (const d of screen.getAllDisplays()) {
    const win = new BrowserWindow({ ...d.bounds, frame: false, show: false, focusable: false, skipTaskbar: true, resizable: false, hasShadow: false, roundedCorners: false, thickFrame: false, backgroundColor: '#000000', webPreferences: webPreferences() })
    const entry = { win, displayId: d.id, playing: null as boolean | null }
    walls.push(entry)
    win.once('ready-to-show', () => {
      try {
        const how = win32.attachToDesktop(win, win32.isWindows ? screen.dipToScreenRect(null, d.bounds) : d.bounds)
        console.log(`[wallpaper] display ${d.id}: ${how}`)
        win.showInactive()
      } catch (e) { console.error('[wallpaper] could not attach', e); win.destroy() }
    })
    win.webContents.on('did-finish-load', () => { entry.playing = null; updatePlaying() })
    open(win, 'wallpaper')
  }
}

function syncOverlay() {
  overlay?.destroy()
  overlay = null
  if (!state.widgetsOn || (!win32.isWindows && !process.env.RYUKEN_WINDOWED)) return
  const win = new BrowserWindow({ ...screen.getPrimaryDisplay().workArea, frame: false, transparent: true, show: false, focusable: false, skipTaskbar: true, resizable: false, hasShadow: false, webPreferences: webPreferences() })
  overlay = win
  win.setIgnoreMouseEvents(true, { forward: true })
  win.once('ready-to-show', () => { win.showInactive(); win32.pinToBottom(win) })
  // A raised widget layer would sit over other apps, so any focus change drops it back down.
  win.on('blur', () => { win.setFocusable(false); win32.pinToBottom(win) })
  // System sound for the Sound widget; Chromium only grants this from a user gesture.
  win.webContents.on('did-finish-load', () => { win.webContents.executeJavaScript('window.__listen?.()', true).catch(() => {}) })
  open(win, 'overlay')
}

let onBattery = false
function updatePlaying() {
  const blocked = state.paused || (state.settings.pauseOnBattery && onBattery)
  for (const x of walls) {
    if (x.win.isDestroyed()) continue
    const d = screen.getAllDisplays().find((q) => q.id === x.displayId)
    const covered = state.settings.pauseWhenCovered && !!d && win32.isCovered(screen.dipToScreenRect ? screen.dipToScreenRect(null, d.workArea) : d.workArea)
    const playing = !blocked && !covered
    if (playing !== x.playing) { x.playing = playing; x.win.webContents.send('play', playing) }
  }
}

/** Windows behind the icons get no mouse events, so tell them where the pointer is. */
function followPointer() {
  let lx = -1, ly = -1
  setInterval(() => {
    if (!walls.some((x) => x.playing)) return
    const p = screen.getCursorScreenPoint(), click = win32.desktopClick()
    if (!click && p.x === lx && p.y === ly) return
    lx = p.x; ly = p.y
    const d = screen.getDisplayNearestPoint(p)
    const x = walls.find((q) => q.displayId === d.id)
    if (x?.playing && !x.win.isDestroyed()) x.win.webContents.send('pointer', { x: (p.x - d.bounds.x) / d.bounds.width, y: (p.y - d.bounds.y) / d.bounds.height, click })
  }, 33)
}

function rotate() {
  const key = () => { const d = new Date(); return state.settings.rotate === 'hour' ? `${d.toDateString()} ${d.getHours()}` : d.toDateString() }
  let last = key(), mode = state.settings.rotate
  setInterval(() => {
    const k = key()
    if (mode === state.settings.rotate && k !== last && mode !== 'never' && state.scene !== 'custom') dispatch({ set: { scene: nextScene(state) } })
    last = k; mode = state.settings.rotate
  }, 20_000)
}

// ---- Tray

const icon = () => nativeImage.createFromPath(join(__dirname, '../../resources/icon.png'))

function buildTray() {
  if (!tray) {
    tray = new Tray(icon().resize({ width: 32, height: 32 }))
    tray.setToolTip('Ryuken')
    tray.on('click', openHub)
  }
  tray.setContextMenu(Menu.buildFromTemplate([
    { label: 'Open Ryuken', accelerator: 'Ctrl+Alt+R', click: openHub },
    { label: 'Next scene', accelerator: 'Ctrl+Alt+N', click: () => dispatch({ set: { scene: nextScene(state) } }) },
    { type: 'separator' },
    { label: 'Wallpaper', type: 'checkbox', checked: state.wallpaperOn, click: () => dispatch({ set: { wallpaperOn: !state.wallpaperOn } }) },
    { label: 'Widgets', type: 'checkbox', checked: state.widgetsOn, click: () => dispatch({ set: { widgetsOn: !state.widgetsOn } }) },
    { label: 'Pause motion', type: 'checkbox', checked: state.paused, click: () => dispatch({ set: { paused: !state.paused } }) },
    { type: 'separator' },
    { label: 'Quit Ryuken', click: () => app.quit() },
  ]))
}

// ---- Files the user picked, and only those

const fileUrl = (p: string) => `ryuken-file://local/${encodeURIComponent(p)}`
const picked = new Set<string>()
function allowed(url: string) {
  return picked.has(url) || state.custom?.url === url || state.widgets.some((w) => w.options.photo === url)
}
function serveFile(req: Request): Response {
  const path = decodeURIComponent(new URL(req.url).pathname.slice(1)), type = MIME[extname(path).toLowerCase()]
  if (!type || !allowed(fileUrl(path)) || !existsSync(path)) return new Response(null, { status: 404 })
  const size = statSync(path).size
  const m = /^bytes=(\d+)-(\d*)$/.exec(req.headers.get('range') ?? '')
  const start = m ? Number(m[1]) : 0, end = m && m[2] ? Math.min(Number(m[2]), size - 1) : size - 1
  if (start > end) return new Response(null, { status: 416, headers: { 'content-range': `bytes */${size}` } })
  const headers: Record<string, string> = { 'content-type': type, 'accept-ranges': 'bytes', 'content-length': String(end - start + 1) }
  if (m) headers['content-range'] = `bytes ${start}-${end}/${size}`
  return new Response(Readable.toWeb(createReadStream(path, { start, end })) as ReadableStream, { status: m ? 206 : 200, headers })
}
async function pick(title: string, extensions: string[]) {
  const opts = { title, properties: ['openFile' as const], filters: [{ name: title, extensions }] }
  const r = hub ? await dialog.showOpenDialog(hub, opts) : await dialog.showOpenDialog(opts)
  const path = r.filePaths[0]
  if (!path) return null
  picked.add(fileUrl(path))
  return path
}

function handlers() {
  ipcMain.handle('getState', () => state)
  ipcMain.on('dispatch', (_e, op: Op) => dispatch(op))
  ipcMain.handle('stats', stats)
  ipcMain.handle('media', () => currentMedia())
  ipcMain.on('mediaKey', (_e, k) => win32.mediaKey(k))
  ipcMain.handle('weather', (_e, c, f) => fetchWeather(c, f))
  ipcMain.handle('findCity', (_e, n) => searchCity(n))
  ipcMain.handle('getClean', win32.getClean)
  ipcMain.handle('setClean', (_e, p) => win32.setClean(p))
  ipcMain.handle('pickPhoto', async () => { const p = await pick('Choose a photo', IMAGE); return p && fileUrl(p) })
  ipcMain.handle('pickWallpaper', async () => {
    const p = await pick('Choose a picture or video', [...IMAGE, ...VIDEO])
    return p && { path: p, url: fileUrl(p), name: basename(p), kind: VIDEO.includes(extname(p).slice(1).toLowerCase()) ? 'video' : 'image' }
  })
  ipcMain.on('window', (e, action) => {
    const win = BrowserWindow.fromWebContents(e.sender)
    if (win !== hub || !win) return
    if (action === 'close') win.close()
    else if (action === 'minimize') win.minimize()
    else if (win.isMaximized()) win.unmaximize()
    else win.maximize()
  })
  ipcMain.on('hitTest', (_e, over: boolean) => overlay?.setIgnoreMouseEvents(!over, { forward: true }))
  ipcMain.on('wantKeyboard', (_e, want: boolean) => {
    if (!overlay) return
    overlay.setFocusable(want)
    if (want) overlay.focus()
    win32.pinToBottom(overlay)
  })
}

// ---- Start

if (!app.requestSingleInstanceLock()) app.quit()
else {
  app.setAppUserModelId('app.ryuken.desktop')
  app.on('second-instance', openHub)
  app.on('window-all-closed', () => { /* Ryuken lives in the tray. */ })
  app.on('before-quit', () => {
    if (quitting) return
    quitting = true
    if (saveTimer) { clearTimeout(saveTimer); save() }
    stopMedia()
    for (const x of walls) if (!x.win.isDestroyed()) x.win.destroy()
    overlay?.destroy()
    win32.restoreWallpaper()
  })
  void app.whenReady().then(() => {
    state = read()
    onBattery = powerMonitor.isOnBatteryPower()
    protocol.handle('ryuken-file', serveFile)
    session.defaultSession.setPermissionRequestHandler((wc, p, cb) => cb(wc === overlay?.webContents && (p === 'media' || p === 'display-capture')))
    session.defaultSession.setDisplayMediaRequestHandler((_req, cb) => {
      desktopCapturer.getSources({ types: ['screen'], thumbnailSize: { width: 0, height: 0 } })
        .then(([video]) => cb(video ? { video, audio: 'loopback' } : {})).catch(() => cb({}))
    })
    handlers()
    buildTray()
    syncWalls()
    syncOverlay()
    if (!startHidden) openHub()
    globalShortcut.register('Control+Alt+R', openHub)
    globalShortcut.register('Control+Alt+N', () => dispatch({ set: { scene: nextScene(state) } }))
    followPointer()
    rotate()

    let relayout: NodeJS.Timeout | null = null
    const screensChanged = () => { if (relayout) clearTimeout(relayout); relayout = setTimeout(() => { syncWalls(); syncOverlay() }, 800) }
    screen.on('display-added', screensChanged)
    screen.on('display-removed', screensChanged)
    screen.on('display-metrics-changed', screensChanged)
    powerMonitor.on('on-battery', () => { onBattery = true; updatePlaying() })
    powerMonitor.on('on-ac', () => { onBattery = false; updatePlaying() })
    setInterval(() => {
      if (walls.some((x) => !win32.isAlive(x.win))) screensChanged()
      else updatePlaying()
    }, 1000)
  })
}
