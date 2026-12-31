import type { SceneId } from '../shared/types'
import { FRAGMENTS, HEADER } from './shaders'
import { createRyu } from './ryu'
import { createKoi } from './koi'

export interface SceneInput {
  colors: readonly string[]
  params: readonly number[]
}
export interface Ripple { x: number; y: number; t: number }
/** Everything a scene sees each frame. Pointer and ripples are 0..1 from the top left. */
export interface Frame {
  w: number; h: number; t: number; dt: number
  mx: number; my: number
  input: SceneInput
  ripples: Ripple[]
}
export interface Painter { draw(f: Frame): void; destroy?(): void }

export const rgb = (hex: string): [number, number, number] => {
  const n = parseInt(hex.slice(1), 16)
  return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255]
}

function glPainter(canvas: HTMLCanvasElement, frag: string): Painter {
  const gl = canvas.getContext('webgl2', { antialias: false, alpha: false, preserveDrawingBuffer: true, powerPreference: 'low-power' })
  if (!gl) throw new Error('This scene needs WebGL 2, which is turned off or unsupported on this graphics card.')
  const compile = (type: number, src: string) => {
    const s = gl.createShader(type)!
    gl.shaderSource(s, src)
    gl.compileShader(s)
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS) && !gl.isContextLost()) throw new Error(gl.getShaderInfoLog(s) ?? 'shader')
    return s
  }
  const p = gl.createProgram()!
  gl.attachShader(p, compile(gl.VERTEX_SHADER, '#version 300 es\nin vec2 a;void main(){gl_Position=vec4(a,0,1);}'))
  gl.attachShader(p, compile(gl.FRAGMENT_SHADER, HEADER + frag))
  gl.bindAttribLocation(p, 0, 'a')
  gl.linkProgram(p)
  gl.useProgram(p)
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  gl.enableVertexAttribArray(0)
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0)
  const u = (n: string) => gl.getUniformLocation(p, n)
  const loc = { R: u('R'), T: u('T'), M: u('M'), C: u('C'), P: u('P') }
  return {
    draw(f) {
      gl.viewport(0, 0, f.w, f.h)
      gl.uniform2f(loc.R, f.w, f.h)
      gl.uniform1f(loc.T, f.t)
      gl.uniform2f(loc.M, f.mx, 1 - f.my)
      gl.uniform3fv(loc.C, f.input.colors.flatMap(rgb))
      gl.uniform3f(loc.P, f.input.params[0], f.input.params[1], f.input.params[2])
      gl.drawArrays(gl.TRIANGLES, 0, 3)
    },
    destroy() { gl.getExtension('WEBGL_lose_context')?.loseContext() },
  }
}

const TWO_D: Partial<Record<SceneId, (c: CanvasRenderingContext2D) => Painter>> = { ryu: createRyu, koi: createKoi }

export interface SceneHandle {
  set(input: SceneInput): void
  pointer(x: number, y: number): void
  ripple(x: number, y: number): void
  play(on: boolean): void
  /** Draw one frame at a fixed moment, for thumbnails. */
  still(t: number): void
  destroy(): void
}

export function mountScene(
  canvas: HTMLCanvasElement, id: SceneId, first: SceneInput,
  opts: { fps?: number; quality?: number; size?: [number, number] } = {},
): SceneHandle {
  const make2d = TWO_D[id]
  const painter = make2d ? make2d(canvas.getContext('2d', { alpha: false })!) : glPainter(canvas, FRAGMENTS[id]!)
  // Shaders are soft, so they can render below native size; line work cannot.
  const quality = opts.quality ?? (make2d ? 1 : 0.75)
  const gap = 1000 / (opts.fps ?? 60)
  let input = first, raf = 0, last = 0, time = 40, playing = false, dead = false
  let tx = 0.62, ty = 0.42, mx = tx, my = ty
  let ripples: Ripple[] = []

  const size = () => {
    const k = Math.min(window.devicePixelRatio || 1, 2) * quality
    const [w, h] = opts.size ?? [canvas.clientWidth, canvas.clientHeight].map((v) => Math.max(2, Math.round(v * k)))
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; return true }
    return false
  }
  const paint = (dt: number) => {
    size()
    const speed = 0.15 + input.params[0] * 1.7
    time += dt * speed
    const ease = 1 - Math.exp(-dt * 4)
    mx += (tx - mx) * ease; my += (ty - my) * ease
    ripples = ripples.map((r) => ({ ...r, t: r.t + dt })).filter((r) => r.t < 5)
    painter.draw({ w: canvas.width, h: canvas.height, t: time, dt: dt * speed, mx, my, input, ripples })
  }
  const tick = (now: number) => {
    raf = requestAnimationFrame(tick)
    const since = now - last
    if (since < gap - 2) return
    last = now
    paint(Math.min(since / 1000, 0.1))
  }
  const ro = new ResizeObserver(() => { if (!dead && !playing) paint(0) })
  ro.observe(canvas)

  return {
    set(next) { input = next; if (!playing) paint(0) },
    pointer(x, y) { tx = x; ty = y },
    ripple(x, y) { ripples.push({ x, y, t: 0 }) },
    play(on) {
      if (on === playing) return
      playing = on
      cancelAnimationFrame(raf)
      if (on) { last = performance.now(); raf = requestAnimationFrame(tick) }
    },
    still(t) {
      time = t
      if (make2d) for (let i = 0; i < 90; i++) paint(1 / 30)
      paint(0)
    },
    destroy() { dead = true; cancelAnimationFrame(raf); ro.disconnect(); painter.destroy?.() },
  }
}
