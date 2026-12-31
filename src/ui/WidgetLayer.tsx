import { useRef, useState, type PointerEvent } from 'react'
import type { State, Widget } from '../shared/types'
import { WIDGETS } from '../shared/widgets'
import { WidgetView } from './widgets'

const MARGIN = 28
const CONTROLS = 'input, textarea, button, label, a'

export function WidgetBox({ w, state }: { w: Widget; state: State }) {
  const d = WIDGETS[w.type]
  return (
    <div className="widget" data-type={w.type} data-material={w.type === 'clock' && w.options.face === 'dial' ? 'none' : w.material} style={{ width: w.type === 'clock' && w.options.face === 'dial' ? d.h : d.w, height: d.h }}>
      <WidgetView w={w} state={state} change={(options) => window.ryuken.dispatch({ widget: w.id, patch: { options } })} />
    </div>
  )
}

interface Props {
  state: State
  width: number
  height: number
  /** How much the whole layer is shrunk on screen, so drags still track the pointer. */
  zoom?: number
  editing?: boolean
  selected?: string | null
  onSelect?: (id: string | null) => void
}

export function WidgetLayer({ state, width, height, zoom = 1, editing, selected, onSelect }: Props) {
  const [drag, setDrag] = useState<{ id: string; fx: number; fy: number } | null>(null)
  const from = useRef({ x: 0, y: 0, fx: 0, fy: 0, moved: false })

  const room = (w: Widget) => {
    const d = WIDGETS[w.type], bw = w.type === 'clock' && w.options.face === 'dial' ? d.h : d.w
    return { x: Math.max(1, width - MARGIN * 2 - bw * w.scale), y: Math.max(1, height - MARGIN * 2 - d.h * w.scale) }
  }
  // Edges and the centre line are sticky; everywhere else is free.
  const snap = (f: number, space: number) => {
    const c = Math.min(1, Math.max(0, f))
    for (const s of [0, 0.5, 1]) if (Math.abs(c - s) * space < 12) return s
    return c
  }
  const down = (e: PointerEvent, w: Widget) => {
    onSelect?.(w.id)
    if ((state.locked && !editing) || e.button !== 0) return
    if (!editing && (e.target as Element).closest(CONTROLS)) return
    if (editing) e.preventDefault()
    e.currentTarget.setPointerCapture(e.pointerId)
    from.current = { x: e.clientX, y: e.clientY, fx: w.fx, fy: w.fy, moved: false }
    setDrag({ id: w.id, fx: w.fx, fy: w.fy })
  }
  const move = (e: PointerEvent, w: Widget) => {
    if (drag?.id !== w.id) return
    const o = from.current, r = room(w), dx = (e.clientX - o.x) / zoom, dy = (e.clientY - o.y) / zoom
    if (!o.moved && Math.hypot(dx, dy) < 4) return
    o.moved = true
    setDrag({ id: w.id, fx: snap(o.fx + dx / r.x, r.x), fy: snap(o.fy + dy / r.y, r.y) })
  }
  const up = (w: Widget) => {
    if (drag?.id === w.id && from.current.moved) window.ryuken.dispatch({ widget: w.id, patch: { fx: drag.fx, fy: drag.fy } })
    setDrag(null)
  }

  return (
    <div className="layer" style={{ width, height, transform: zoom === 1 ? undefined : `scale(${zoom})` }}
      onPointerDown={(e) => { if (e.target === e.currentTarget) onSelect?.(null) }}>
      {state.widgets.map((w) => {
        const p = drag?.id === w.id ? drag : w, r = room(w)
        return (
          <div key={w.id} className="slot" data-widget data-drag={drag?.id === w.id} data-selected={selected === w.id} data-free={editing || !state.locked}
            tabIndex={editing ? 0 : undefined} role={editing ? 'button' : undefined} aria-label={editing ? `${WIDGETS[w.type].name} widget` : undefined}
            style={{ transform: `translate(${MARGIN + p.fx * r.x}px, ${MARGIN + p.fy * r.y}px) scale(${w.scale})` }}
            onPointerDown={(e) => down(e, w)} onPointerMove={(e) => move(e, w)} onPointerUp={() => up(w)} onPointerCancel={() => setDrag(null)}
            onKeyDown={(e) => {
              if (!editing || e.target !== e.currentTarget) return
              const k = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key]
              if (k) { e.preventDefault(); window.ryuken.dispatch({ widget: w.id, patch: { fx: w.fx + (k[0] * 16) / r.x, fy: w.fy + (k[1] * 16) / r.y } }) }
              else if (e.key === 'Enter') onSelect?.(w.id)
              else if (e.key === 'Delete') { onSelect?.(null); window.ryuken.dispatch({ remove: w.id }) }
            }}>
            <div inert={editing}><WidgetBox w={w} state={state} /></div>
          </div>
        )
      })}
    </div>
  )
}
