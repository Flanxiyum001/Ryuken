import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent, type ReactNode } from 'react'
import type { CleanDesktop, SceneId, State, Widget, WidgetType } from '../shared/types'
import { SCENES, SCENE_LIST, sceneParams, sceneVariant } from '../shared/scenes'
import { WIDGETS, makeWidget } from '../shared/widgets'
import { Scene, Still } from './Scene'
import { WidgetBox, WidgetLayer } from './WidgetLayer'
import { CitySearch } from './widgets'
import { themeVars, useSize } from './hooks'

const TABS = ['Scenes', 'Widgets', 'Desktop', 'Settings'] as const
type Tab = (typeof TABS)[number]
type Panel = SceneId | 'custom'
const send: typeof window.ryuken.dispatch = (op) => window.ryuken.dispatch(op)

export function Mark() {
  return (
    <svg className="mark" viewBox="0 0 48 48" aria-hidden="true">
      <circle cx="24" cy="24" r="23" fill="var(--accent)" />
      <path d="M35 13c-9-6-23-1-23 7 0 9 21 4 21 11 0 5-9 6-17 2" fill="none" stroke="var(--on-accent)" strokeWidth="6.4" strokeLinecap="round" />
      <path d="M33 6l2.6 5.2L41 9l-1.4 5.6 4.4 3.2-6.6 1.6-6.2-4z" fill="var(--on-accent)" />
    </svg>
  )
}

export function Hub({ state, screen }: { state: State; screen: { w: number; h: number } }) {
  const [tab, setTab] = useState<Tab>('Scenes')
  const [open, setOpen] = useState<Panel>(state.scene)
  const [undo, setUndo] = useState<{ text: string; back: Partial<State> } | null>(null)
  const timer = useRef(0)
  const offerUndo = (text: string, back: Partial<State>) => {
    setUndo({ text, back })
    clearTimeout(timer.current)
    timer.current = window.setTimeout(() => setUndo(null), 7000)
  }
  // The hub wears whatever scene is open in front of you.
  const worn = tab === 'Scenes' ? { ...state, scene: open === 'custom' && !state.custom ? state.scene : open } : state
  return (
    <div className="hub" style={themeVars(worn)}>
      <header className="bar">
        <Mark /><h1>Ryuken</h1>
        <nav>{TABS.map((t) => <button key={t} aria-current={t === tab ? 'page' : undefined} onClick={() => setTab(t)}>{t}</button>)}</nav>
        <button className="pause" aria-pressed={state.paused} onClick={() => send({ set: { paused: !state.paused } })}>{state.paused ? 'Resume motion' : 'Pause motion'}</button>
        <div className="win">
          <button aria-label="Minimise" onClick={() => window.ryuken.window('minimize')}><svg viewBox="0 0 12 12"><path d="M1 6h10" /></svg></button>
          <button aria-label="Maximise" onClick={() => window.ryuken.window('maximize')}><svg viewBox="0 0 12 12"><path d="M1.5 1.5h9v9h-9z" /></svg></button>
          <button aria-label="Close" onClick={() => window.ryuken.window('close')}><svg viewBox="0 0 12 12"><path d="M1.5 1.5l9 9M10.5 1.5l-9 9" /></svg></button>
        </div>
      </header>
      {tab === 'Scenes' && <Scenes state={state} open={open} setOpen={setOpen} offerUndo={offerUndo} />}
      {tab === 'Widgets' && <Widgets state={state} screen={screen} offerUndo={offerUndo} />}
      {tab === 'Desktop' && <Desktop state={state} />}
      {tab === 'Settings' && <Settings state={state} />}
      <div className="toast" role="status" data-show={!!undo}>
        {undo && <><span>{undo.text}</span><button onClick={() => { send({ set: undo.back }); setUndo(null) }}>Undo</button></>}
      </div>
    </div>
  )
}

// ---- Scenes: a folding screen. One panel stands open, the rest are folded beside it.

type Offer = (text: string, back: Partial<State>) => void

function Scenes({ state, open, setOpen, offerUndo }: { state: State; open: Panel; setOpen: (p: Panel) => void; offerUndo: Offer }) {
  const panels: Panel[] = [...SCENE_LIST.map((s) => s.id), 'custom']
  const [live, setLive] = useState(false)
  // Let the panel finish unfolding before the real thing starts moving inside it.
  useEffect(() => { setLive(false); const t = setTimeout(() => setLive(true), 420); return () => clearTimeout(t) }, [open])
  const keys = (e: KeyboardEvent) => {
    const d = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0
    if (!d) return
    e.preventDefault()
    const next = panels[(panels.indexOf(open) + d + panels.length) % panels.length]
    setOpen(next)
    document.getElementById(`panel-${next}`)?.focus()
  }
  return (
    <main className="scenes">
      <div className="byobu" role="radiogroup" aria-label="Scenes" onKeyDown={keys}>
        {panels.map((id, i) => {
          const on = id === open, name = id === 'custom' ? 'Your own' : SCENES[id].name
          return (
            <button key={id} id={`panel-${id}`} className="fold" role="radio" aria-checked={on} aria-label={name} tabIndex={on ? 0 : -1} data-side={i % 2 ? 'b' : 'a'} data-used={state.scene === id} onClick={() => setOpen(id)}>
              <div className="art">
                {id === 'custom' && !state.custom ? <div className="blank" /> : <Still state={state} id={id} />}
                {on && live && (id !== 'custom' || state.custom) && <div className="live"><Scene state={state} id={id} playing={!state.paused} fps={60} /></div>}
              </div>
              <span>{name}</span>
            </button>
          )
        })}
      </div>
      {open === 'custom' ? <OwnFile state={state} /> : <SceneControls state={state} id={open} offerUndo={offerUndo} />}
    </main>
  )
}

function SceneControls({ state, id, offerUndo }: { state: State; id: SceneId; offerUndo: Offer }) {
  const s = SCENES[id], params = sceneParams(state, id), chosen = state.variants[id] ?? 0, used = state.scene === id
  const tuned = JSON.stringify(params) !== JSON.stringify(s.params.map((p) => p.value))
  return (
    <section className="tune">
      <div className="about"><h2>{s.name}</h2><p>{s.about}</p></div>
      <div className="ways" role="radiogroup" aria-label="Colours">
        {s.variants.map((v, i) => (
          <button key={v.name} role="radio" aria-checked={i === chosen} onClick={() => send({ set: { variants: { ...state.variants, [id]: i } } })}>
            <i>{[0, 1, 2, 3].map((k) => <b key={k} style={{ background: v.c[k] }} />)}</i>{v.name}
          </button>
        ))}
      </div>
      <div className="dials">
        {s.params.map((p, i) => <Slider key={p.label} label={p.label} value={params[i]} onChange={(v) => send({ set: { params: { ...state.params, [id]: params.map((x, k) => (k === i ? v : x)) } } })} />)}
        {tuned && <button className="link" onClick={() => send({ set: { params: { ...state.params, [id]: undefined } } })}>Reset</button>}
      </div>
      <div className="acts">
        <button className="primary" disabled={used && state.wallpaperOn} onClick={() => { offerUndo(`${s.name} is your wallpaper`, { scene: state.scene, wallpaperOn: state.wallpaperOn }); send({ set: { scene: id, wallpaperOn: true } }) }}>{used && state.wallpaperOn ? 'On your desktop' : 'Set as wallpaper'}</button>
        <button onClick={() => { offerUndo(`${s.name} and its widgets are set`, { scene: state.scene, widgets: state.widgets, wallpaperOn: state.wallpaperOn, widgetsOn: state.widgetsOn }); send({ set: { scene: id, wallpaperOn: true, widgetsOn: true, widgets: s.look.map(([t, x, y, extra]) => makeWidget(t, x, y, extra)) } }) }}>Set with its widgets</button>
      </div>
    </section>
  )
}

function OwnFile({ state }: { state: State }) {
  const pick = async () => { const c = await window.ryuken.pickWallpaper(); if (c) send({ set: { custom: c, scene: 'custom', wallpaperOn: true } }) }
  const used = state.scene === 'custom'
  return (
    <section className="tune">
      <div className="about"><h2>Your own</h2><p>{state.custom ? state.custom.name : 'Any picture, or an MP4 or WebM video that loops.'}</p></div>
      <div /><div />
      <div className="acts">
        {state.custom && <button className="primary" disabled={used} onClick={() => send({ set: { scene: 'custom', wallpaperOn: true } })}>{used ? 'On your desktop' : 'Set as wallpaper'}</button>}
        <button className={state.custom ? '' : 'primary'} onClick={pick}>{state.custom ? 'Choose another file' : 'Choose a file'}</button>
      </div>
    </section>
  )
}

function Slider({ label, value, onChange, min = 0, max = 1, step = 0.01 }: { label: string; value: number; onChange: (v: number) => void; min?: number; max?: number; step?: number }) {
  return (
    <label className="slider"><span>{label}</span>
      <input type="range" min={min} max={max} step={step} value={value} style={{ '--v': `${((value - min) / (max - min)) * 100}%` } as CSSProperties} onChange={(e) => onChange(Number(e.target.value))} />
    </label>
  )
}

// ---- Widgets: your desktop in miniature, with a tray to add from.

function Widgets({ state, screen, offerUndo }: { state: State; screen: { w: number; h: number }; offerUndo: Offer }) {
  const [ref, size] = useSize<HTMLDivElement>(), [sel, setSel] = useState<string | null>(null)
  const zoom = Math.min(size.w / screen.w, size.h / screen.h) || 0
  const w = state.widgets.find((x) => x.id === sel)
  const add = (type: WidgetType) => {
    // Step each new one along so they never land in a pile.
    const n = state.widgets.length, made = makeWidget(type, 0.3 + (n % 4) * 0.13, 0.3 + (n % 3) * 0.17)
    send({ add: made }); setSel(made.id)
    if (!state.widgetsOn) send({ set: { widgetsOn: true } })
  }
  return (
    <main className="arrange">
      <div className="stage" ref={ref}>
        <div className="mini" style={{ width: screen.w * zoom, height: screen.h * zoom }}>
          <Still state={state} id={state.scene} />
          {zoom > 0 && <WidgetLayer state={state} width={screen.w} height={screen.h} zoom={zoom} editing selected={sel} onSelect={setSel} />}
        </div>
      </div>
      <aside className="tray" aria-label="Add a widget">
        {(Object.keys(WIDGETS) as WidgetType[]).map((t) => <TrayItem key={t} type={t} state={state} onAdd={() => add(t)} />)}
      </aside>
      <section className="tune inspect">
        {w ? <Inspector w={w} key={w.id} onRemove={() => { offerUndo(`${WIDGETS[w.type].name} removed`, { widgets: state.widgets }); send({ remove: w.id }); setSel(null) }} />
          : <div className="about"><h2>{state.widgets.length ? 'Drag to arrange' : 'Nothing here yet'}</h2><p>{state.widgets.length ? 'Pick a widget to change its look, or add one from the tray.' : 'Add a widget from the tray and it lands on your desktop.'}</p></div>}
        <div className="acts"><Switch label="Show widgets" on={state.widgetsOn} onChange={(v) => send({ set: { widgetsOn: v } })} /><Switch label="Lock in place" on={state.locked} onChange={(v) => send({ set: { locked: v } })} /></div>
      </section>
    </main>
  )
}

function TrayItem({ type, state, onAdd }: { type: WidgetType; state: State; onAdd: () => void }) {
  const d = WIDGETS[type], [sample] = useState(() => makeWidget(type, 0, 0, {
    id: `tray-${type}`, options: type === 'note' ? { text: 'Call the framer about Thursday' } : type === 'tasks' ? { tasks: [{ id: '1', text: 'Water the fern', done: true }, { id: '2', text: 'Send the invoice', done: false }] } : {},
  }))
  const k = Math.min(132 / d.w, 92 / d.h)
  return (
    <button className="add" onClick={onAdd} aria-label={`Add ${d.name}`} title={d.about}>
      <div className="peek" inert><div style={{ width: d.w * k, height: d.h * k }}><div style={{ transform: `scale(${k})`, transformOrigin: '0 0' }}><WidgetBox w={sample} state={state} /></div></div></div>
      <span>{d.name}</span>
    </button>
  )
}

function Inspector({ w, onRemove }: { w: Widget; onRemove: () => void }) {
  const patch = (p: Partial<Widget>) => send({ widget: w.id, patch: p })
  const dial = w.type === 'clock' && w.options.face === 'dial'
  return (
    <>
      <div className="about"><h2>{WIDGETS[w.type].name}</h2><p>{WIDGETS[w.type].about}</p></div>
      <div className="opts">
        {w.type === 'clock' && <Choice label="Face" value={w.options.face ?? 'poster'} options={[['poster', 'Poster'], ['dial', 'Dial'], ['words', 'Words'], ['pixel', 'Pixel']]} onChange={(face) => patch({ options: { face } })} />}
        {!dial && <Choice label="Backing" value={w.material} options={[['solid', 'Light'], ['contrast', 'Bold'], ['bare', 'None']]} onChange={(material) => patch({ material })} />}
        {w.type === 'photo' && w.options.photo && <button onClick={async () => { const photo = await window.ryuken.pickPhoto(); if (photo) patch({ options: { photo } }) }}>Change photo</button>}
      </div>
      <div className="dials"><Slider label="Size" min={0.6} max={2} step={0.05} value={w.scale} onChange={(scale) => patch({ scale })} /><button className="link" onClick={onRemove}>Remove</button></div>
    </>
  )
}

function Choice<T extends string>({ label, value, options, onChange }: { label: string; value: T; options: [T, string][]; onChange: (v: T) => void }) {
  return (
    <div className="choice" role="radiogroup" aria-label={label}><span>{label}</span>
      <div>{options.map(([v, name]) => <button key={v} role="radio" aria-checked={v === value} onClick={() => onChange(v)}>{name}</button>)}</div>
    </div>
  )
}

export function Switch({ label, note, on, onChange }: { label: string; note?: string; on: boolean; onChange: (v: boolean) => void }) {
  return <label className="switch"><span>{label}{note && <small>{note}</small>}</span><input type="checkbox" role="switch" checked={on} onChange={(e) => onChange(e.target.checked)} /></label>
}

// ---- Desktop: put the clutter away.

function Desktop({ state }: { state: State }) {
  const [c, set] = useState<CleanDesktop | null | undefined>(undefined)
  useEffect(() => { void window.ryuken.getClean().then(set) }, [])
  const flip = (p: Partial<CleanDesktop>) => { set((o) => (o ? { ...o, ...p } : o)); void window.ryuken.setClean(p).then((r) => r && set(r)) }
  const all = !!c && c.hideIcons && c.hideTaskbar
  return (
    <main className="clean">
      <div className="mini" data-dark={c?.darkMode}>
        <Still state={state} id={state.scene} />
        <div className="icons" data-gone={c?.hideIcons}>{Array.from({ length: 13 }, (_, i) => <i key={i}><b /></i>)}</div>
        <div className="shelf" data-gone={c?.hideTaskbar}>{Array.from({ length: 7 }, (_, i) => <b key={i} />)}</div>
      </div>
      <section>
        <h2>Put the clutter away</h2>
        {c === null ? <p>These switches change Windows itself, so they only work when Ryuken runs on Windows.</p> : <>
          <p>These change Windows itself and stay as you leave them. Flip one back any time.</p>
          <Switch label="Hide desktop icons" note="Your files stay in the Desktop folder." on={!!c?.hideIcons} onChange={(v) => flip({ hideIcons: v })} />
          <Switch label="Tuck the taskbar away" note="It slides back when you touch the bottom edge." on={!!c?.hideTaskbar} onChange={(v) => flip({ hideTaskbar: v })} />
          <Switch label="Dark mode" note="For Windows and the apps that follow it." on={!!c?.darkMode} onChange={(v) => flip({ darkMode: v })} />
          <button className="primary" onClick={() => flip({ hideIcons: !all, hideTaskbar: !all })}>{all ? 'Bring everything back' : 'Clear the desktop'}</button>
        </>}
      </section>
    </main>
  )
}

// ---- Settings

function Settings({ state }: { state: State }) {
  const s = state.settings, put = (p: Partial<State['settings']>) => send({ set: { settings: { ...s, ...p } } })
  const group = (title: string, body: ReactNode) => <section><h2>{title}</h2>{body}</section>
  return (
    <main className="settings">
      {group('Wallpaper', <>
        <Switch label="Show the wallpaper" on={state.wallpaperOn} onChange={(v) => send({ set: { wallpaperOn: v } })} />
        <Choice label="Change scene" value={s.rotate} options={[['never', 'Never'], ['hour', 'Every hour'], ['day', 'Every day']]} onChange={(rotate) => put({ rotate })} />
        <Choice label="Smoothness" value={String(s.fps) as '30' | '60'} options={[['30', '30 fps'], ['60', '60 fps']]} onChange={(v) => put({ fps: Number(v) as 30 | 60 })} />
      </>)}
      {group('Save power', <>
        <Switch label="Rest behind full windows" note="Motion stops when an app covers the desktop, games included." on={s.pauseWhenCovered} onChange={(v) => put({ pauseWhenCovered: v })} />
        <Switch label="Rest on battery" on={s.pauseOnBattery} onChange={(v) => put({ pauseOnBattery: v })} />
        <Switch label="Start with Windows" note="Opens quietly in the tray." on={s.autostart} onChange={(v) => put({ autostart: v })} />
      </>)}
      {group('Time and weather', <>
        <Switch label="24-hour clock" on={s.clock24} onChange={(v) => put({ clock24: v })} />
        <Choice label="Temperature" value={s.fahrenheit ? 'f' : 'c'} options={[['c', 'Celsius'], ['f', 'Fahrenheit']]} onChange={(v) => put({ fahrenheit: v === 'f' })} />
        {s.city ? <p className="here">{s.city.name}<button className="link" onClick={() => put({ city: null })}>Change city</button></p> : <CitySearch onPick={(city) => put({ city })} />}
      </>)}
    </main>
  )
}
