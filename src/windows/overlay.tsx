import './base.css'
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { layoutZoom } from '../shared/widgets'
import { WidgetLayer } from '../ui/WidgetLayer'
import { listen } from '../ui/audio'
import { themeVars, useAppState } from '../ui/hooks'

const TYPING = 'input:not([type=checkbox]), textarea'

/** The layer covers the whole desktop but only catches the mouse while it is over a widget. */
function App() {
  const state = useAppState(), [size, setSize] = useState({ w: innerWidth, h: innerHeight })
  useEffect(() => {
    let over = false, held = false
    const test = (e: PointerEvent | MouseEvent) => {
      if (held) return
      const now = !!document.elementFromPoint(e.clientX, e.clientY)?.closest('[data-widget]')
      if (now !== over) window.ryuken.hitTest((over = now))
    }
    const down = (e: PointerEvent) => { held = true; if ((e.target as Element).closest(TYPING)) window.ryuken.wantKeyboard(true) }
    const up = (e: PointerEvent) => { held = false; test(e) }
    const out = () => window.ryuken.wantKeyboard(false)
    const blur = () => { (document.activeElement as HTMLElement | null)?.blur() }
    const resize = () => setSize({ w: innerWidth, h: innerHeight })
    addEventListener('mousemove', test); addEventListener('pointerdown', down, true); addEventListener('pointerup', up, true)
    document.addEventListener('focusout', out); addEventListener('blur', blur); addEventListener('resize', resize)
    return () => {
      removeEventListener('mousemove', test); removeEventListener('pointerdown', down, true); removeEventListener('pointerup', up, true)
      document.removeEventListener('focusout', out); removeEventListener('blur', blur); removeEventListener('resize', resize)
    }
  }, [])
  const zoom = layoutZoom(size.w, size.h)
  return state && <div style={themeVars(state)}><WidgetLayer state={state} width={size.w / zoom} height={size.h / zoom} zoom={zoom} /></div>
}

// Called by the main process with a user gesture, which Chromium requires for system sound.
;(window as any).__listen = () => listen().catch((e) => console.warn('[sound]', e.message))
createRoot(document.getElementById('root')!).render(<App />)
