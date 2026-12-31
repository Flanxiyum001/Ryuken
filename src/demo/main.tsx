import '../ui/fonts.css'
import '../ui/widgets.css'
import '../ui/hub.css'
import './demo.css'
import { useEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { bridge, clean as firstClean, onClean, ui } from './bridge'
import { Hub, Mark } from '../ui/Hub'
import { Scene } from '../ui/Scene'
import { WidgetLayer } from '../ui/WidgetLayer'
import { themeVars, useAppState, useNow, useSize } from '../ui/hooks'
import type { SceneHandle } from '../scenes/engine'

window.ryuken = bridge
const DW = 1600 // The pretend desktop is laid out at this width, then scaled to the browser.
const ICONS = [['This PC', 'pc'], ['Recycle Bin', 'bin'], ['Projects', 'dir'], ['Invoices', 'dir'], ['notes.txt', 'doc'], ['final_v7.psd', 'doc'], ['Screenshots', 'dir']] as const

function Icon({ kind }: { kind: string }) {
  return (
    <svg viewBox="0 0 48 48" aria-hidden="true">
      {kind === 'dir' && <><path d="M4 12a3 3 0 0 1 3-3h11l5 5h18a3 3 0 0 1 3 3v3H4z" fill="#d9971e" /><path d="M4 18h40v19a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3z" fill="#ffcd53" /></>}
      {kind === 'doc' && <><path d="M11 5h18l9 9v29H11z" fill="#fff" /><path d="M29 5l9 9h-9z" fill="#b8c3d3" /><path d="M16 21h16M16 27h16M16 33h10" stroke="#6f7f96" strokeWidth="2.4" /></>}
      {kind === 'pc' && <><rect x="4" y="8" width="40" height="26" rx="3" fill="#2d6fd2" /><path d="M7 11h34v20H7z" fill="#8fd0ff" /><path d="M18 34h12l2 7H16z" fill="#7c8798" /></>}
      {kind === 'bin' && <><path d="M11 13h26l-3 30H14z" fill="#e6eef6" /><path d="M8 9h32v5H8z" fill="#a9bacb" /><path d="M20 20v16M28 20v16" stroke="#7d90a5" strokeWidth="2.6" /></>}
    </svg>
  )
}

function App() {
  const state = useAppState(), now = useNow(5000), [ref, size] = useSize<HTMLDivElement>()
  const [hub, setHub] = useState<'open' | 'max' | 'hidden'>('open'), [clean, setClean] = useState(firstClean), [pos, setPos] = useState({ x: 0, y: 0 })
  const scene = useRef<SceneHandle | null>(null), grab = useRef<{ x: number; y: number } | null>(null)
  useEffect(() => onClean(setClean), [])
  useEffect(() => { ui.window = (a) => setHub((h) => (a === 'maximize' ? (h === 'max' ? 'open' : 'max') : 'hidden')) }, [])
  const narrow = size.w > 0 && size.w < 900
  const zoom = size.w ? Math.max(size.w / DW, 0.4) : 0, shelf = (clean.hideTaskbar ? 0 : 48) + (clean.hideIcons ? 0 : 66)
  if (!state) return null
  const at = (e: React.PointerEvent) => [e.clientX / innerWidth, e.clientY / innerHeight] as const
  return (
    <div className="desk" ref={ref} style={themeVars(state)} data-dark={clean.darkMode}
      onPointerMove={(e) => scene.current?.pointer(...at(e))}
      onPointerDown={(e) => { if (!(e.target as Element).closest('.window, .slot, .taskbar')) scene.current?.ripple(...at(e)) }}>
      {state.wallpaperOn ? <Scene state={state} id={state.scene} playing={!state.paused && hub !== 'max'} fps={state.settings.fps} onReady={(h) => { scene.current = h }} /> : <div className="stock" />}
      <ul className="desk-icons" data-gone={clean.hideIcons} aria-hidden="true">{ICONS.map(([n, k]) => <li key={n}><Icon kind={k} />{n}</li>)}</ul>
      {state.widgetsOn && zoom > 0 && <WidgetLayer state={state} width={size.w / zoom} height={(size.h - shelf) / zoom} zoom={zoom} />}
      {hub !== 'hidden' && (
        <div className="window" data-max={hub === 'max' || narrow} style={hub === 'max' || narrow ? undefined : { translate: `${pos.x}px ${pos.y}px` }}
          onPointerDown={(e) => { const t = e.target as Element; if (t.closest('.bar') && !t.closest('button')) { grab.current = { x: e.clientX - pos.x, y: e.clientY - pos.y }; e.currentTarget.setPointerCapture(e.pointerId) } }}
          onPointerMove={(e) => { if (grab.current) setPos({ x: e.clientX - grab.current.x, y: Math.max(-innerHeight * 0.06, e.clientY - grab.current.y) }) }}
          onPointerUp={() => { grab.current = null }} onPointerCancel={() => { grab.current = null }}>
          <Hub state={state} screen={{ w: size.w / (zoom || 1), h: (size.h - shelf) / (zoom || 1) }} />
        </div>
      )}
      <footer className="taskbar" data-gone={clean.hideTaskbar}>
        <span className="demo-note">Browser demo. Weather, music and system readings are samples.</span>
        <button className="app" data-on={hub !== 'hidden'} onClick={() => setHub((h) => (h === 'hidden' ? 'open' : 'hidden'))}><Mark />{hub === 'hidden' ? 'Open Ryuken' : 'Show desktop'}</button>
        <time>{now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}<br />{now.toLocaleDateString()}</time>
      </footer>
    </div>
  )
}
createRoot(document.getElementById('root')!).render(<App />)
