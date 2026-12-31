import { describe, expect, it } from 'vitest'
import { defaultState, reduce, restore } from '../src/shared/state'
import { SCENE_LIST, nextScene, sceneParams, sceneVariant } from '../src/shared/scenes'
import { WIDGETS, layoutZoom, makeWidget } from '../src/shared/widgets'
import { describe as sky, readForecast } from '../src/shared/weather'
import { inWords } from '../src/ui/widgets'
import { Chain, turn } from '../src/scenes/chain'

const lum = (hex: string) => {
  const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
  return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}
const contrast = (a: string, b: string) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05) }

describe('state', () => {
  it('survives a missing or broken file', () => {
    for (const bad of [null, 'x', 4, {}, { scene: 'nope', widgets: 'no' }]) expect(restore(bad).scene).toBe('ryu')
  })
  it('drops unknown widgets and clamps the rest', () => {
    const s = restore({ widgets: [{ id: 'a', type: 'toaster' }, { id: 'b', type: 'clock', fx: 9, fy: -3, scale: 50, material: 'solid' }] })
    expect(s.widgets).toHaveLength(1)
    expect(s.widgets[0]).toMatchObject({ fx: 1, fy: 0, scale: 2 })
  })
  it('will not restore a custom scene without its file', () => expect(restore({ scene: 'custom' }).scene).toBe('ryu'))
  it('round-trips', () => { const s = defaultState(); expect(restore(JSON.parse(JSON.stringify(s)))).toEqual(s) })
  it('adds, patches and removes widgets', () => {
    let s = { ...defaultState(), widgets: [] as ReturnType<typeof makeWidget>[] }
    const w = makeWidget('note')
    s = reduce(s, { add: w })
    s = reduce(s, { widget: w.id, patch: { fx: 2, options: { text: 'hi' } } })
    expect(s.widgets[0]).toMatchObject({ fx: 1, options: { text: 'hi' } })
    expect(reduce(s, { remove: w.id }).widgets).toEqual([])
  })
})

describe('scenes', () => {
  it('cycle through every one', () => {
    let s = defaultState()
    const seen = new Set<string>()
    for (const _ of SCENE_LIST) { seen.add(s.scene); s = { ...s, scene: nextScene(s) } }
    expect(seen.size).toBe(SCENE_LIST.length)
    expect(s.scene).toBe('ryu')
  })
  it('fall back when a saved colourway or slider is missing', () => {
    const s = { ...defaultState(), variants: { ryu: 99 }, params: { ryu: [0.1] } }
    expect(sceneVariant(s, 'ryu').name).toBe('Celadon')
    expect(sceneParams(s, 'ryu')).toEqual([0.1, 0.6, 0.6])
  })
  for (const s of SCENE_LIST) for (const v of s.variants) it(`${s.name}, ${v.name}: text is readable`, () => {
    expect(contrast(v.ui.ink, v.ui.bg), 'ink on bg').toBeGreaterThanOrEqual(4.5)
    expect(contrast(v.ui.ink, v.ui.panel), 'ink on panel').toBeGreaterThanOrEqual(4.5)
    expect(contrast(v.ui.onAccent, v.ui.accent), 'button').toBeGreaterThanOrEqual(3)
  })
  it.each([[1024, 728], [1366, 728], [1920, 1032], [3840, 2112]])('looks never overlap at %i by %i', (sw, sh) => {
    const z = layoutZoom(sw, sh), W = sw / z, H = sh / z, m = 28
    for (const s of SCENE_LIST) {
      const boxes = s.look.map(([t, x, y, e]) => {
        const k = e?.scale ?? 1, w = (e?.options?.face === 'dial' ? WIDGETS[t].h : WIDGETS[t].w) * k, h = WIDGETS[t].h * k
        return { t, l: m + x * (W - 2 * m - w), u: m + y * (H - 2 * m - h), w, h }
      })
      boxes.forEach((a, i) => boxes.slice(i + 1).forEach((b) => {
        const hit = a.l < b.l + b.w && b.l < a.l + a.w && a.u < b.u + b.h && b.u < a.u + a.h
        expect(hit, `${s.name}: ${a.t} and ${b.t}`).toBe(false)
      }))
    }
  })
  it('only place widgets that exist', () => { for (const s of SCENE_LIST) for (const [t] of s.look) expect(WIDGETS[t]).toBeTruthy() })
})

describe('clock in words', () => {
  const at = (h: number, m: number) => inWords(new Date(2026, 0, 1, h, m))
  it.each([[0, 0, 'twelve o’clock'], [9, 58, 'ten o’clock'], [16, 10, 'ten past four'], [23, 45, 'quarter to twelve'], [12, 30, 'half past twelve'], [12, 35, 'twenty-five to one']])('%i:%i', (h, m, t) => expect(at(h, m)).toBe(t))
})

describe('weather', () => {
  it('starts the hours from now and stops at the end of the data', () => {
    const time = Array.from({ length: 24 }, (_, i) => `2026-01-01T${String(i).padStart(2, '0')}:00`)
    const w = readForecast({ current: { time: '2026-01-01T18:15', temperature_2m: 5, weather_code: 61, wind_speed_10m: 2, is_day: 0 }, hourly: { time, temperature_2m: time.map((_, i) => i) }, daily: { temperature_2m_max: [9], temperature_2m_min: [1] } })
    expect(w.hours.map((h) => h.hour)).toEqual([18, 20, 22])
    expect(sky(w.code).icon).toBe('rain')
  })
})

describe('chain', () => {
  it('keeps its joints evenly spaced and never folds', () => {
    const c = new Chain(30, 0, 0, 10, 0.15)
    for (let i = 0; i < 200; i++) c.lead(Math.cos(i / 9) * 90, Math.sin(i / 9) * 90, i / 9 + Math.PI / 2)
    for (let i = 1; i < 30; i++) {
      const a = c.joints[i - 1], b = c.joints[i]
      expect(Math.hypot(a.x - b.x, a.y - b.y)).toBeCloseTo(10)
      expect(Math.abs(turn(a.a, b.a))).toBeLessThanOrEqual(0.1501)
    }
  })
})
