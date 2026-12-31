import './base.css'
import { useEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import type { SceneHandle } from '../scenes/engine'
import { Scene } from '../ui/Scene'
import { useAppState } from '../ui/hooks'

function App() {
  const state = useAppState(), scene = useRef<SceneHandle | null>(null), [playing, setPlaying] = useState(true)
  useEffect(() => {
    const a = window.ryuken.onPlay(setPlaying)
    const b = window.ryuken.onPointer((p) => { scene.current?.pointer(p.x, p.y); if (p.click) scene.current?.ripple(p.x, p.y) })
    return () => { a(); b() }
  }, [])
  return state && <Scene state={state} id={state.scene} playing={playing} fps={state.settings.fps} onReady={(h) => { scene.current = h }} />
}
createRoot(document.getElementById('root')!).render(<App />)
