import type { Op, State, Widget } from './types'
import { SCENES, isScene } from './scenes'
import { WIDGETS, makeWidget } from './widgets'

export function defaultState(): State {
  return {
    version: 1,
    scene: 'ryu',
    variants: {},
    params: {},
    custom: null,
    widgets: SCENES.ryu.look.map(([type, fx, fy, extra]) => makeWidget(type, fx, fy, extra)),
    wallpaperOn: true,
    widgetsOn: true,
    locked: false,
    paused: false,
    settings: {
      fps: 60, pauseWhenCovered: true, pauseOnBattery: true, autostart: false,
      rotate: 'never', clock24: true, fahrenheit: false, city: null,
    },
  }
}

const clamp = (n: number, a: number, b: number) => Math.min(b, Math.max(a, n))

const tidy = (w: Widget): Widget => ({ ...w, fx: clamp(w.fx, 0, 1), fy: clamp(w.fy, 0, 1), scale: clamp(w.scale, 0.6, 2) })

export function reduce(s: State, op: Op): State {
  if ('set' in op) return { ...s, ...op.set, version: 1 }
  if ('add' in op) return { ...s, widgets: [...s.widgets, tidy(op.add)] }
  if ('remove' in op) return { ...s, widgets: s.widgets.filter((w) => w.id !== op.remove) }
  return {
    ...s,
    widgets: s.widgets.map((w) =>
      w.id === op.widget
        ? tidy({ ...w, ...op.patch, options: { ...w.options, ...op.patch.options } })
        : w),
  }
}

/** Merge a saved file over the defaults, dropping anything this version cannot draw. */
export function restore(saved: unknown): State {
  const d = defaultState()
  if (!saved || typeof saved !== 'object') return d
  const s = saved as Partial<State>
  const custom = s.custom && typeof s.custom.path === 'string' ? s.custom : null
  const sceneOk = s.scene === 'custom' ? !!custom : isScene(s.scene)
  return {
    ...d,
    ...s,
    version: 1,
    custom,
    scene: sceneOk ? s.scene! : d.scene,
    widgets: Array.isArray(s.widgets)
      ? s.widgets
          .filter((w) => w && w.id && w.type in WIDGETS)
          .map((w) => tidy({ ...w, fx: Number(w.fx) || 0, fy: Number(w.fy) || 0, scale: Number(w.scale) || 1, options: { ...w.options } }))
      : d.widgets,
    settings: { ...d.settings, ...s.settings },
  }
}
