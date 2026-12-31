import './base.css'
import { createRoot } from 'react-dom/client'
import { layoutZoom } from '../shared/widgets'
import { Hub } from '../ui/Hub'
import { useAppState } from '../ui/hooks'

function App() {
  const state = useAppState()
  const { availWidth: w, availHeight: h } = screen, zoom = layoutZoom(w, h)
  return state && <Hub state={state} screen={{ w: w / zoom, h: h / zoom }} />
}
createRoot(document.getElementById('root')!).render(<App />)
