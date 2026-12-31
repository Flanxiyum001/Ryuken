import { useEffect, useRef, useState } from 'react'
import type { State } from '../shared/types'
import { bareInk, uiColors } from '../shared/scenes'

export function useAppState(): State | null {
  const [s, set] = useState<State | null>(null)
  useEffect(() => {
    const off = window.ryuken.onState(set)
    void window.ryuken.getState().then((v) => set((now) => now ?? v))
    return off
  }, [])
  return s
}

export function useNow(ms = 1000): Date {
  const [d, set] = useState(() => new Date())
  useEffect(() => { const i = setInterval(() => set(new Date()), ms); return () => clearInterval(i) }, [ms])
  return d
}

/** Ask for something now and then again on a timer. */
export function usePoll<T>(fn: () => Promise<T>, ms: number, deps: unknown[] = []): { value: T | null; error: string | null } {
  const [r, set] = useState<{ value: T | null; error: string | null }>({ value: null, error: null })
  const latest = useRef(fn)
  latest.current = fn
  useEffect(() => {
    let live = true
    const go = () => latest.current().then(
      (value) => { if (live) set({ value, error: null }) },
      (e) => { if (live) set((o) => ({ value: o.value, error: String(e?.message ?? e) })) })
    void go()
    const i = setInterval(go, ms)
    return () => { live = false; clearInterval(i) }
  }, [ms, ...deps])
  return r
}

/** Measures an element, including one that only appears on a later render. */
export function useSize<T extends HTMLElement>() {
  const [el, ref] = useState<T | null>(null), [size, set] = useState({ w: 0, h: 0 })
  useEffect(() => {
    if (!el) return
    const ro = new ResizeObserver(([e]) => set({ w: e.contentRect.width, h: e.contentRect.height }))
    ro.observe(el)
    return () => ro.disconnect()
  }, [el])
  return [ref, size] as const
}

export function themeVars(s: State): React.CSSProperties {
  const c = uiColors(s)
  return { '--bg': c.bg, '--panel': c.panel, '--ink': c.ink, '--accent': c.accent, '--on-accent': c.onAccent, '--bare': bareInk(s) } as React.CSSProperties
}

export const reducedMotion = () => matchMedia('(prefers-reduced-motion: reduce)').matches
