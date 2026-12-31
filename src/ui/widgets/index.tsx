import { useEffect, useId, useRef, useState, type FormEvent, type ReactNode } from 'react'
import type { City, State, Widget, WidgetOptions } from '../../shared/types'
import { uid } from '../../shared/widgets'
import { describe } from '../../shared/weather'
import { levels } from '../audio'
import { reducedMotion, useNow, usePoll } from '../hooks'

export interface Props { w: Widget; state: State; change: (o: WidgetOptions) => void }

const two = (n: number) => String(n).padStart(2, '0')
const hour = (d: Date, h24: boolean) => (h24 ? d.getHours() : d.getHours() % 12 || 12)

// ---- Clock

function Clock({ w, state }: Props) {
  const now = useNow(), h24 = state.settings.clock24
  const h = two(hour(now, h24)), m = two(now.getMinutes())
  const label = now.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })
  const date = now.toLocaleDateString([], { weekday: 'long', day: 'numeric', month: 'long' })
  if (w.options.face === 'dial') return <Dial now={now} label={label} />
  if (w.options.face === 'words') return <div className="clock words" role="img" aria-label={label}><p>{inWords(now)}</p><small>{date}</small></div>
  if (w.options.face === 'pixel') return <div className="clock pixel" role="img" aria-label={label}><p>{h}<i data-on={now.getSeconds() % 2 === 0}>:</i>{m}</p><small>{date}</small></div>
  return (
    <div className="clock poster" role="img" aria-label={label}>
      <p>{h}</p><p>{m}</p>
      <small>{now.toLocaleDateString([], { weekday: 'long' })}<br />{now.toLocaleDateString([], { day: 'numeric', month: 'long' })}</small>
    </div>
  )
}

function Dial({ now, label }: { now: Date; label: string }) {
  const s = now.getSeconds(), m = now.getMinutes() + s / 60, h = (now.getHours() % 12) + m / 60
  const hand = (deg: number, len: number, width: number, color: string, back = 0) =>
    <line x1="0" y1={back} x2="0" y2={-len} stroke={color} strokeWidth={width} strokeLinecap="round" transform={`rotate(${deg})`} />
  return (
    <svg className="dial" viewBox="-100 -100 200 200" role="img" aria-label={label}>
      <circle r="98" fill="var(--panel)" />
      {Array.from({ length: 60 }, (_, i) => i % 5
        ? <circle key={i} r="1.1" cy="-86" fill="var(--ink)" transform={`rotate(${i * 6})`} />
        : <rect key={i} x="-2.4" y="-91" width="4.8" height={i % 15 ? 11 : 22} rx="1" fill="var(--ink)" transform={`rotate(${i * 6})`} />)}
      {hand(h * 30, 46, 9, 'var(--ink)')}{hand(m * 6, 72, 6, 'var(--ink)')}{hand(s * 6, 80, 2, 'var(--accent)', 18)}
      <circle r="6.5" fill="var(--accent)" />
    </svg>
  )
}

const ONES = ['twelve', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven']
const STEPS = ['', 'five past', 'ten past', 'quarter past', 'twenty past', 'twenty-five past', 'half past', 'twenty-five to', 'twenty to', 'quarter to', 'ten to', 'five to']
export function inWords(d: Date): string {
  const step = Math.round(d.getMinutes() / 5), h = (d.getHours() + (step > 6 ? 1 : 0)) % 12
  return step % 12 === 0 ? `${ONES[h]} o’clock` : `${STEPS[step]} ${ONES[h]}`
}

// ---- Calendar

function Calendar() {
  const now = useNow(30_000), y = now.getFullYear(), mo = now.getMonth()
  const lead = (new Date(y, mo, 1).getDay() + 6) % 7, days = new Date(y, mo + 1, 0).getDate()
  return (
    <div className="calendar">
      <header><b>{now.getDate()}</b><span>{now.toLocaleDateString([], { month: 'long' })}<br />{now.toLocaleDateString([], { weekday: 'long' })}</span></header>
      <div className="days" aria-hidden="true">
        {['M', 'T', 'W', 'T', 'F', 'S', 'S'].map((d, i) => <i key={i}>{d}</i>)}
        {Array.from({ length: lead }, (_, i) => <span key={`b${i}`} />)}
        {Array.from({ length: days }, (_, i) => <span key={i} data-today={i + 1 === now.getDate()} data-past={i + 1 < now.getDate()}>{i + 1}</span>)}
      </div>
    </div>
  )
}

// ---- Weather

function Sky({ icon }: { icon: ReturnType<typeof describe>['icon'] }) {
  const cloud = (dy = 0) => <path transform={`translate(0 ${dy})`} d="M20 48a12 12 0 0 1 1-24 17 17 0 0 1 32-3 14 14 0 0 1 5 27z" fill="currentColor" />
  const sun = (x: number, y: number, r: number) => <g transform={`translate(${x} ${y})`} fill="var(--accent)"><circle r={r} />
    {Array.from({ length: 8 }, (_, i) => <rect key={i} x="-1.8" y={-r - 9} width="3.6" height="6" rx="1.8" transform={`rotate(${i * 45})`} />)}</g>
  const drops = (el: (x: number, i: number) => ReactNode) => [24, 38, 52].map(el)
  return (
    <svg className="sky" viewBox="0 0 76 72" aria-hidden="true">
      {icon === 'sun' && sun(38, 36, 17)}
      {icon === 'partly' && <>{sun(52, 22, 11)}{cloud(8)}</>}
      {icon === 'cloud' && cloud(8)}
      {icon === 'fog' && <>{cloud(-2)}{[54, 63].map((y) => <rect key={y} x="12" y={y} width="50" height="4" rx="2" fill="currentColor" />)}</>}
      {icon === 'rain' && <>{cloud(-6)}{drops((x, i) => <rect key={i} x={x} y={49 + (i % 2) * 5} width="4" height="13" rx="2" fill="var(--accent)" transform={`rotate(16 ${x} 52)`} />)}</>}
      {icon === 'snow' && <>{cloud(-6)}{drops((x, i) => <circle key={i} cx={x} cy={53 + (i % 2) * 8} r="3.4" fill="var(--accent)" />)}</>}
      {icon === 'storm' && <>{cloud(-6)}<path d="M40 40 28 57h9l-4 13 14-19h-9l5-11z" fill="var(--accent)" /></>}
    </svg>
  )
}

export function CitySearch({ onPick }: { onPick: (c: City) => void }) {
  const [found, setFound] = useState<City[] | null>(null), [text, setText] = useState(''), [msg, setMsg] = useState('')
  const id = useId()
  const go = async (e: FormEvent) => {
    e.preventDefault()
    if (!text.trim()) return
    setMsg('Searching')
    try {
      const r = await window.ryuken.findCity(text.trim())
      setFound(r); setMsg(r.length ? '' : `No city called “${text.trim()}”. Check the spelling.`)
    } catch { setMsg('Could not reach the weather service. Check your connection.') }
  }
  return (
    <form className="city" onSubmit={go}>
      <label htmlFor={id}>Your city</label>
      <div className="field"><input id={id} value={text} onChange={(e) => setText(e.target.value)} placeholder="Lisbon" /><button>Find</button></div>
      {msg && <p role="status">{msg}</p>}
      {!!found?.length && <ul>{found.slice(0, 3).map((c) => <li key={c.lat + ',' + c.lon}><button type="button" onClick={() => onPick(c)}>{c.name}</button></li>)}</ul>}
    </form>
  )
}

function Weather({ state }: Props) {
  const { city, fahrenheit } = state.settings
  const { value: v, error } = usePoll(async () => (city ? window.ryuken.weather(city, fahrenheit) : null), 15 * 60_000, [city?.lat, city?.lon, fahrenheit])
  if (!city) return <div className="weather empty"><CitySearch onPick={(c) => window.ryuken.dispatch({ set: { settings: { ...state.settings, city: c } } })} /></div>
  if (!v) return <div className="weather empty"><p>{error ? 'No forecast right now. Ryuken will try again in 15 minutes.' : `Getting the weather for ${city.name.split(',')[0]}`}</p></div>
  const d = describe(v.code), temps = v.hours.map((h) => h.temp), lo = Math.min(...temps), span = Math.max(...temps) - lo || 1
  return (
    <div className="weather">
      <div className="now"><b>{Math.round(v.temp)}°</b><Sky icon={d.icon} /></div>
      <p>{d.text} in {city.name.split(',')[0]}, {Math.round(v.low)}° to {Math.round(v.high)}°</p>
      <div className="hours">
        {v.hours.map((h) => <div key={h.hour}><i style={{ height: 6 + ((h.temp - lo) / span) * 26 }} /><span>{two(h.hour)}</span></div>)}
      </div>
    </div>
  )
}

// ---- System

function System() {
  const { value: s } = usePoll(() => window.ryuken.stats(), 2000)
  const bars = [['Processor', s?.cpu], ['Memory', s?.memory], ['Disk', s?.disk]] as const
  return (
    <div className="system">
      {bars.map(([name, v = 0]) => (
        <div key={name} role="meter" aria-label={name} aria-valuenow={Math.round(v * 100)} aria-valuemin={0} aria-valuemax={100}>
          <div className="tank" data-high={v > 0.9}><i style={{ transform: `translateY(${100 - Math.max(4, v * 100)}%)` }} /><b>{s ? Math.round(v * 100) : '–'}</b></div>
          <span>{name}</span>
        </div>
      ))}
    </div>
  )
}

// ---- Media

const Glyph = ({ d }: { d: string }) => <svg viewBox="0 0 24 24" aria-hidden="true"><path d={d} fill="currentColor" /></svg>
const PLAY = 'M7 4.5v15l12.5-7.5z', PAUSE = 'M6.5 5h4v14h-4zM13.5 5h4v14h-4z', NEXT = 'M5 5v14l10-7zM16 5h3v14h-3z', PREV = 'M19 5v14L9 12zM5 5h3v14H5z'

function Media() {
  const { value: m } = usePoll(() => window.ryuken.media(), 1500)
  const seed = [...(m?.title ?? 'quiet')].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7)
  return (
    <div className="media">
      <svg className="disc" viewBox="-50 -50 100 100" data-spin={!!m?.playing} aria-hidden="true">
        <circle r="50" fill="var(--w-ink)" />
        {[44, 38, 32, 26].map((r, i) => <circle key={r} r={r} fill="none" stroke={(seed >> i) & 1 ? 'var(--accent)' : 'var(--w-bg, var(--bg))'} strokeWidth={1 + ((seed >> (i * 3)) % 4)} strokeDasharray={`${20 + ((seed >> (i * 2)) % 60)} ${12 + ((seed >> i) % 30)}`} opacity=".85" />)}
        <circle r="17" fill="var(--accent)" /><circle r="4" fill="var(--w-bg, var(--bg))" />
      </svg>
      <div className="track">
        <b>{m?.title || 'Nothing playing'}</b>
        <span>{m ? m.artist : 'Start a song in any app'}</span>
        <div className="keys">
          <button aria-label="Previous track" disabled={!m} onClick={() => window.ryuken.mediaKey('prev')}><Glyph d={PREV} /></button>
          <button aria-label={m?.playing ? 'Pause' : 'Play'} disabled={!m} onClick={() => window.ryuken.mediaKey('play')}><Glyph d={m?.playing ? PAUSE : PLAY} /></button>
          <button aria-label="Next track" disabled={!m} onClick={() => window.ryuken.mediaKey('next')}><Glyph d={NEXT} /></button>
        </div>
      </div>
    </div>
  )
}

// ---- Sound

function Sound() {
  const ref = useRef<HTMLDivElement>(null)
  useEffect(() => {
    const bars = [...ref.current!.children] as HTMLElement[]
    const paint = (t: number) => levels(t / 1000).forEach((v, i) => { bars[i].style.transform = `scaleY(${Math.max(0.04, v)})` })
    if (reducedMotion()) { paint(0); return }
    let raf = 0, last = 0
    const loop = (t: number) => { raf = requestAnimationFrame(loop); if (t - last > 30) { last = t; paint(t) } }
    raf = requestAnimationFrame(loop)
    return () => cancelAnimationFrame(raf)
  }, [])
  return <div className="sound" ref={ref} role="img" aria-label="Sound levels">{Array.from({ length: 36 }, (_, i) => <i key={i} />)}</div>
}

// ---- Note

function Note({ w, change }: Props) {
  const [text, set] = useState(w.options.text ?? ''), typing = useRef(false), timer = useRef(0)
  useEffect(() => { if (!typing.current) set(w.options.text ?? '') }, [w.options.text])
  return (
    <textarea className="note" aria-label="Note" value={text} placeholder="Write something down" spellCheck={false}
      onFocus={() => { typing.current = true }}
      onBlur={() => { typing.current = false; clearTimeout(timer.current); change({ text }) }}
      onChange={(e) => { const v = e.target.value; set(v); clearTimeout(timer.current); timer.current = window.setTimeout(() => change({ text: v }), 500) }} />
  )
}

// ---- Tasks

function Tasks({ w, change }: Props) {
  const tasks = w.options.tasks ?? [], [text, set] = useState('')
  const add = (e: FormEvent) => { e.preventDefault(); if (text.trim()) { change({ tasks: [...tasks, { id: uid(), text: text.trim(), done: false }] }); set('') } }
  const left = tasks.filter((t) => !t.done).length
  return (
    <div className="tasks">
      <header><b>{left}</b><span>{left === 1 ? 'thing left' : 'things left'}</span>
        {left < tasks.length && <button onClick={() => change({ tasks: tasks.filter((t) => !t.done) })}>Clear done</button>}</header>
      <ul>{tasks.map((t) => (
        <li key={t.id}><label><input type="checkbox" checked={t.done} onChange={() => change({ tasks: tasks.map((x) => (x.id === t.id ? { ...x, done: !x.done } : x)) })} /><span>{t.text}</span></label></li>
      ))}</ul>
      <form onSubmit={add}><input aria-label="New task" value={text} onChange={(e) => set(e.target.value)} placeholder="Add a task" /></form>
    </div>
  )
}

// ---- Focus

function Focus({ w, change }: Props) {
  const total = (w.options.minutes ?? 25) * 60
  const [end, setEnd] = useState<number | null>(null), [rest, setRest] = useState(total)
  useEffect(() => { setEnd(null); setRest(total) }, [total])
  useEffect(() => {
    if (!end) return
    const i = setInterval(() => { const r = Math.max(0, Math.round((end - Date.now()) / 1000)); setRest(r); if (!r) setEnd(null) }, 250)
    return () => clearInterval(i)
  }, [end])
  const done = rest === 0, fresh = rest === total && !end
  return (
    <div className="focus">
      <i style={{ transform: `translateY(${(rest / total) * 100}%)` }} />
      <b role="timer">{done ? 'Done' : `${Math.floor(rest / 60)}:${two(rest % 60)}`}</b>
      <div>
        {fresh && <button aria-label="Five minutes less" onClick={() => change({ minutes: Math.max(5, (w.options.minutes ?? 25) - 5) })}>−5</button>}
        {!done && <button onClick={() => (end ? setEnd(null) : setEnd(Date.now() + rest * 1000))}>{end ? 'Pause' : fresh ? 'Start' : 'Resume'}</button>}
        {fresh && <button aria-label="Five minutes more" onClick={() => change({ minutes: Math.min(120, (w.options.minutes ?? 25) + 5) })}>+5</button>}
        {!fresh && <button onClick={() => { setEnd(null); setRest(total) }}>Reset</button>}
      </div>
    </div>
  )
}

// ---- Photo

function Photo({ w, change }: Props) {
  const choose = async () => { const url = await window.ryuken.pickPhoto(); if (url) change({ photo: url }) }
  return w.options.photo
    ? <div className="photo"><img src={w.options.photo} alt="" draggable={false} /></div>
    : <div className="photo empty"><button onClick={choose}>Choose a photo</button></div>
}

const VIEWS: Record<Widget['type'], (p: Props) => ReactNode> = {
  clock: Clock, calendar: Calendar, weather: Weather, system: System, media: Media, sound: Sound, note: Note, tasks: Tasks, focus: Focus, photo: Photo,
}
export function WidgetView(p: Props) {
  const V = VIEWS[p.w.type]
  return <V {...p} />
}
