import type { Bridge, CleanDesktop, State } from '../shared/types'
import { defaultState, reduce, restore } from '../shared/state'

/** Stands in for Windows in the browser demo. Readings here are made up, and the page says so. */
const KEY = 'ryuken-demo-1'
const load = (): State => { try { const s = localStorage.getItem(KEY); if (s) return restore(JSON.parse(s)) } catch { /* private window */ } return start() }
const start = () => { const s = defaultState(); s.settings.city = { name: 'Kyoto, JP', lat: 35.02, lon: 135.75 }; return s }

let state = load()
if (state.scene === 'custom') state = { ...state, scene: 'ryu', custom: null } // blob: files do not survive a reload
state.widgets = state.widgets.map((w) => (w.options.photo?.startsWith('blob:') ? { ...w, options: { ...w.options, photo: undefined } } : w))
const subs = new Set<(s: State) => void>()

export let clean: CleanDesktop = { hideIcons: false, hideTaskbar: false, darkMode: false }
const cleanSubs = new Set<(c: CleanDesktop) => void>()
export const onClean = (f: (c: CleanDesktop) => void) => { cleanSubs.add(f); return () => { cleanSubs.delete(f) } }
export const ui = { window: (_a: 'close' | 'minimize' | 'maximize') => {} }

const songs = [['Rooftop, 4 a.m.', 'Paper Lanterns'], ['Slow Current', 'Mio & the Tides'], ['Vermilion Line', 'Night Platform']]
let song = 0, playing = true

const file = (accept: string) => new Promise<File | null>((ok) => {
  const i = document.createElement('input')
  i.type = 'file'; i.accept = accept
  i.onchange = () => ok(i.files?.[0] ?? null)
  i.oncancel = () => ok(null)
  i.click()
})
const wave = (a: number, b: number, s: number) => a + b * Math.sin(Date.now() / s)

export const bridge: Bridge = {
  host: 'demo',
  getState: async () => state,
  dispatch(op) {
    state = reduce(state, op)
    subs.forEach((f) => f(state))
    try { localStorage.setItem(KEY, JSON.stringify(state)) } catch { /* fine without */ }
  },
  onState(f) { subs.add(f); return () => { subs.delete(f) } },
  stats: async () => ({ cpu: wave(0.28, 0.16, 2100), memory: wave(0.54, 0.02, 9000), memoryTotalGb: 16, disk: 0.41, uptimeHours: 5 }),
  media: async () => ({ title: songs[song][0], artist: songs[song][1], playing, app: 'demo' }),
  mediaKey(k) { if (k === 'play') playing = !playing; else song = (song + (k === 'next' ? 1 : songs.length - 1)) % songs.length },
  weather: async (_c, f) => {
    const t = (c: number) => (f ? c * 1.8 + 32 : c), h = new Date().getHours()
    return { temp: t(17), high: t(21), low: t(11), code: 2, wind: 9, isDay: true, hours: [17, 19, 21, 18, 14, 12].map((c, i) => ({ hour: (h + i * 2) % 24, temp: t(c) })) }
  },
  findCity: async (n) => [{ name: n, lat: 0, lon: 0 }],
  pickWallpaper: async () => { const f = await file('image/*,video/mp4,video/webm'); return f && { path: f.name, name: f.name, url: URL.createObjectURL(f), kind: f.type.startsWith('video') ? 'video' : 'image' } },
  pickPhoto: async () => { const f = await file('image/*'); return f && URL.createObjectURL(f) },
  getClean: async () => clean,
  setClean: async (p) => { clean = { ...clean, ...p }; cleanSubs.forEach((f) => f(clean)); return clean },
  window: (a) => ui.window(a),
  hitTest() {}, wantKeyboard() {}, onPointer: () => () => {}, onPlay: () => () => {},
}
