import { useEffect, useRef, useState } from 'react'
import type { SceneId, State } from '../shared/types'
import { SCENES, sceneParams, sceneVariant } from '../shared/scenes'
import { mountScene, type SceneHandle } from '../scenes/engine'

interface Props {
  state: State
  id: SceneId | 'custom'
  playing: boolean
  fps?: number
  quality?: number
  onReady?: (h: SceneHandle | null) => void
}

export function Scene(p: Props) {
  if (p.id === 'custom') return <Custom state={p.state} playing={p.playing} />
  return <Drawn key={p.id + (p.fps ?? 60)} {...p} id={p.id} />
}

function Drawn({ state, id, playing, fps, quality, onReady }: Props & { id: SceneId }) {
  const canvas = useRef<HTMLCanvasElement>(null), handle = useRef<SceneHandle | null>(null)
  const [error, setError] = useState<string | null>(null)
  const colors = sceneVariant(state, id).c, params = sceneParams(state, id)
  const sig = JSON.stringify([colors, params])
  useEffect(() => {
    // A canvas keeps its first context for life, so each mount gets a fresh one.
    try {
      const h = mountScene(canvas.current!, id, { colors, params }, { fps, quality })
      handle.current = h
      onReady?.(h)
    } catch (e) { setError((e as Error).message) }
    return () => { handle.current?.destroy(); handle.current = null; onReady?.(null) }
  }, [])
  useEffect(() => { handle.current?.set({ colors, params }) }, [sig])
  useEffect(() => { handle.current?.play(playing) }, [playing])
  if (error) return <p className="scene-error">{error}</p>
  return <canvas ref={canvas} className="scene" role="img" aria-label={`${SCENES[id].name}, animated`} />
}

function Custom({ state, playing }: { state: State; playing: boolean }) {
  const video = useRef<HTMLVideoElement>(null), c = state.custom
  useEffect(() => { if (playing) void video.current?.play().catch(() => {}); else video.current?.pause() }, [playing, c?.url])
  if (!c) return null
  return c.kind === 'video'
    ? <video ref={video} className="scene" src={c.url} muted loop playsInline />
    : <img className="scene" src={c.url} alt="" />
}

// ---- Stills: each scene drawn once per colourway, for the closed panels and the mini desktops.

const stills = new Map<string, string>()
let queue: Promise<unknown> = Promise.resolve()

function still(id: SceneId, colors: readonly string[]): Promise<string> {
  const key = id + colors.join()
  const job = queue.then(async () => {
    if (stills.has(key)) return stills.get(key)!
    await new Promise((r) => setTimeout(r, 30))
    const c = document.createElement('canvas')
    const h = mountScene(c, id, { colors, params: SCENES[id].params.map((x) => x.value) }, { size: [1120, 630] })
    h.still(40)
    const url = c.toDataURL('image/jpeg', 0.86)
    h.destroy()
    stills.set(key, url)
    return url
  })
  queue = job.catch(() => {})
  return job
}

export function Still({ state, id }: { state: State; id: SceneId | 'custom' }) {
  const colors = id === 'custom' ? null : sceneVariant(state, id).c, key = colors ? id + colors.join() : ''
  const [url, set] = useState<string | undefined>(stills.get(key))
  useEffect(() => {
    if (!colors) return
    let live = true
    still(id as SceneId, colors).then((u) => { if (live) set(u) }, () => {})
    return () => { live = false }
  }, [key])
  if (id === 'custom') return <Custom state={state} playing={false} />
  return url ? <img className="scene" src={url} alt="" draggable={false} /> : <div className="scene" style={{ background: colors![0] }} />
}
