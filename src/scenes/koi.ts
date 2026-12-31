import { Chain, hash, lerp, mix, smooth, turn } from './chain'
import type { Frame, Painter } from './engine'

type Ctx = CanvasRenderingContext2D
interface Fish { chain: Chain; a: number; x: number; y: number; size: number; seed: number; flee: number }

const N = 16
const width = (t: number) => (t < 0.3 ? lerp(0.62, 1, smooth(0, 0.3, t)) : lerp(1, 0.16, smooth(0.3, 1, t)))

export function createKoi(c: Ctx): Painter {
  let fish: Fish[] = [], lw = 0, lh = 0

  return {
    draw({ w, h, t, dt, mx, my, input, ripples }: Frame) {
      const [deep, water, pale, red, leaf] = input.colors
      const U = h / 100
      const want = Math.round(lerp(4, 18, input.params[1]))
      if (lw !== w || lh !== h) { fish = []; lw = w; lh = h }
      while (fish.length > want) fish.pop()
      while (fish.length < want) {
        const s = fish.length + 1, size = U * lerp(2.1, 3.9, hash(s * 5.3))
        const x = w * (0.08 + 0.84 * hash(s * 1.7)), y = h * (0.08 + 0.84 * hash(s * 2.9)), a = hash(s * 4.1) * 6.3
        const f: Fish = { chain: new Chain(N, x, y, size * 0.52, 0.32), a, x, y, size, seed: s, flee: 0 }
        for (let i = 0; i < 40; i++) f.chain.lead(x + Math.cos(a) * i * 2, y + Math.sin(a) * i * 2, a)
        f.x = x + Math.cos(a) * 78; f.y = y + Math.sin(a) * 78
        fish.push(f)
      }

      const g = c.createRadialGradient(w * 0.42, h * 0.3, 0, w * 0.5, h * 0.5, Math.hypot(w, h) * 0.62)
      g.addColorStop(0, water); g.addColorStop(1, deep)
      c.fillStyle = g; c.fillRect(0, 0, w, h)
      caustics(c, w, h, U, t, mix(water, pale, 0.42))

      for (const f of fish) {
        // Steer: wander, keep inside, drift to the pointer, bolt from ripples.
        let gx = Math.cos(f.a + Math.sin(t * 0.5 + f.seed * 3) * 0.9), gy = Math.sin(f.a + Math.sin(t * 0.5 + f.seed * 3) * 0.9)
        const pad = h * 0.1
        if (f.x < pad) gx += 1.4; if (f.x > w - pad) gx -= 1.4
        if (f.y < pad) gy += 1.4; if (f.y > h - pad) gy -= 1.4
        const px = mx * w - f.x, py = my * h - f.y, pd = Math.hypot(px, py) || 1
        if (pd > h * 0.12 && pd < h * 0.5) { gx += (px / pd) * 0.45; gy += (py / pd) * 0.45 }
        for (const o of fish) if (o !== f) {
          const dx = f.x - o.x, dy = f.y - o.y, d = Math.hypot(dx, dy) || 1
          if (d < f.size * 6) { gx += (dx / d) * 0.6; gy += (dy / d) * 0.6 }
        }
        for (const r of ripples) {
          const dx = f.x - r.x * w, dy = f.y - r.y * h, d = Math.hypot(dx, dy) || 1
          if (r.t < 0.8 && d < h * 0.4) { gx += (dx / d) * 5; gy += (dy / d) * 5; f.flee = 1 }
        }
        f.flee *= Math.exp(-dt * 1.3)
        const d = turn(f.a, Math.atan2(gy, gx))
        f.a += Math.max(-1, Math.min(1, d)) * dt * (1.3 + f.flee * 5)
        const v = f.size * (1.7 + 0.9 * Math.sin(t * 0.7 + f.seed * 9) + f.flee * 9) * dt
        f.x += Math.cos(f.a) * v; f.y += Math.sin(f.a) * v
        if (dt > 0) f.chain.lead(f.x, f.y, f.a + Math.sin(t * (3.4 + f.flee * 9) + f.seed) * 0.16)
      }
      c.save(); c.globalAlpha = 0.24
      for (const f of fish) koi(c, f, t, U * 2.2, U * 3, mix(deep, '#000000', 0.55), null, pale)
      c.restore()
      for (const f of fish) koi(c, f, t, 0, 0, pale, { red, dark: mix(deep, '#000000', 0.45) }, pale)

      pads(c, w, h, U, t, input.params[2], leaf, deep, red, pale)

      c.lineCap = 'round'
      for (const r of ripples) for (let k = 0; k < 4; k++) {
        const q = r.t - k * 0.28
        if (q <= 0) continue
        const rad = q * h * 0.17, al = Math.max(0, 1 - q / 2.6) * 0.75
        if (al <= 0) continue
        c.globalAlpha = al; c.strokeStyle = mix(water, '#ffffff', 0.72); c.lineWidth = U * 0.36 * (1 - k * 0.18)
        c.beginPath(); c.arc(r.x * w, r.y * h, rad, 0, 7); c.stroke()
      }
      c.globalAlpha = 1
    },
  }
}

/** Light on the pond floor: a wobbling net of soft lines. */
function caustics(c: Ctx, w: number, h: number, U: number, t: number, col: string) {
  c.save(); c.globalAlpha = 0.2; c.strokeStyle = col; c.lineWidth = U * 0.5; c.lineJoin = 'round'
  const s = U * 15
  const pt = (i: number, j: number) => {
    const a = hash(i * 7.1 + j * 13.7) * 6.28
    return [(i + 0.5 * (j & 1)) * s + Math.cos(t * 0.45 + a) * s * 0.27, j * s * 0.84 + Math.sin(t * 0.38 + a * 1.7) * s * 0.27] as const
  }
  c.beginPath()
  for (let j = -1; j * s * 0.84 < h + s; j++) for (let i = -1; i * s < w + s; i++) {
    const [ax, ay] = pt(i, j), [bx, by] = pt(i + 1, j), o = j & 1 ? 1 : 0, [dx, dy] = pt(i + o, j + 1)
    const mx = (ax + bx + dx) / 3, my = (ay + by + dy) / 3
    c.moveTo(ax, ay); c.quadraticCurveTo(mx, my, bx, by)
    c.moveTo(ax, ay); c.quadraticCurveTo(mx, my, dx, dy)
  }
  c.stroke(); c.restore()
}

function koi(c: Ctx, f: Fish, t: number, ox: number, oy: number, base: string, marks: { red: string; dark: string } | null, pale: string) {
  const j = f.chain.joints, S = f.size
  c.save(); c.translate(ox, oy)
  const fin = (i: number, side: number, ang: number, len: number, wid: number) => {
    const p = j[i]
    c.save(); c.translate(p.x, p.y); c.rotate(p.a); c.scale(1, side)
    c.translate(0, S * width(i / N) * 0.7); c.rotate(ang + Math.sin(t * 2.6 + f.seed + i) * 0.18)
    c.beginPath(); c.moveTo(0, -wid * 0.4); c.quadraticCurveTo(len * 0.7, -wid, len, wid * 0.3); c.quadraticCurveTo(len * 0.5, wid, 0, wid * 0.4); c.closePath()
    c.globalAlpha *= marks ? 0.78 : 1; c.fillStyle = marks ? pale : base; c.fill()
    if (marks) { c.strokeStyle = marks.dark; c.globalAlpha *= 0.25; c.lineWidth = S * 0.05; for (let q = 0; q < 3; q++) { c.beginPath(); c.moveTo(0, 0); c.lineTo(len * 0.8, wid * (q - 1) * 0.4); c.stroke() } }
    c.restore()
  }
  for (const s of [1, -1]) { fin(4, s, 2.0, S * 1.7, S * 0.6); fin(9, s, 2.3, S * 0.95, S * 0.36) }
  const e = j[N - 1], sway = Math.sin(t * 3.4 + f.seed - 2) * 0.35
  c.save(); c.translate(e.x, e.y); c.rotate(e.a + Math.PI + sway)
  c.beginPath(); c.moveTo(-S * 0.3, -S * 0.12); c.bezierCurveTo(S * 0.7, -S * 0.3, S * 1.5, -S * 1.1, S * 2.3, -S * 0.8)
  c.quadraticCurveTo(S * 1.6, -S * 0.1, S * 1.5, 0); c.quadraticCurveTo(S * 1.6, S * 0.1, S * 2.3, S * 0.8)
  c.bezierCurveTo(S * 1.5, S * 1.1, S * 0.7, S * 0.3, -S * 0.3, S * 0.12); c.closePath()
  c.globalAlpha *= marks ? 0.85 : 1; c.fillStyle = marks ? pale : base; c.fill(); c.restore()

  const outline = () => {
    c.beginPath()
    const at = (i: number, s: number) => { const p = j[i], r = S * width(i / (N - 1)) * s; return [p.x - Math.sin(p.a) * r, p.y + Math.cos(p.a) * r] as const }
    const p0 = j[0], nose = [p0.x + Math.cos(p0.a) * S * 0.95, p0.y + Math.sin(p0.a) * S * 0.95] as const
    const [ax, ay] = at(0, 1), [bx, by] = at(0, -1)
    c.moveTo(ax, ay)
    for (let i = 1; i < N - 1; i++) { const [x, y] = at(i, 1), [u, v] = at(i + 1, 1); c.quadraticCurveTo(x, y, (x + u) / 2, (y + v) / 2) }
    for (let i = N - 2; i > 0; i--) { const [x, y] = at(i, -1), [u, v] = at(i - 1, -1); c.quadraticCurveTo(x, y, (x + u) / 2, (y + v) / 2) }
    c.lineTo(bx, by); c.quadraticCurveTo(nose[0] + (bx - p0.x) * 0.7, nose[1] + (by - p0.y) * 0.7, nose[0], nose[1])
    c.quadraticCurveTo(nose[0] + (ax - p0.x) * 0.7, nose[1] + (ay - p0.y) * 0.7, ax, ay); c.closePath()
  }
  outline(); c.fillStyle = base; c.fill()
  if (marks) {
    c.save(); c.clip()
    const kind = f.seed % 5
    const spots = kind === 0 ? 0 : 6
    if (kind === 4) { c.fillStyle = marks.red; outline(); c.fill() }
    for (let q = 0; q < spots; q++) {
      const i = Math.min(N - 2, Math.floor(hash(f.seed * 3.3 + q * 1.9) * (N - 2))), p = j[i]
      const off = (hash(f.seed + q * 6.1) - 0.5) * S * 1.3, r = S * (0.45 + 0.6 * hash(f.seed * 2 + q * 8.3))
      c.fillStyle = kind === 4 ? pale : q > 3 && kind !== 1 ? marks.dark : marks.red
      c.beginPath(); c.ellipse(p.x - Math.sin(p.a) * off, p.y + Math.cos(p.a) * off, r * 1.35, r * 0.8, p.a + 0.3 * q, 0, 7); c.fill()
    }
    c.globalAlpha = 0.2; c.strokeStyle = marks.dark; c.lineWidth = S * 0.22
    c.beginPath(); for (let i = 3; i < N; i++) c[i === 3 ? 'moveTo' : 'lineTo'](j[i].x, j[i].y); c.stroke()
    c.restore()
    const p = j[0]
    c.save(); c.translate(p.x, p.y); c.rotate(p.a); c.fillStyle = marks.dark
    for (const s of [1, -1]) { c.beginPath(); c.arc(S * 0.35, s * S * 0.42, S * 0.11, 0, 7); c.fill() }
    c.restore()
  }
  c.restore()
}

function pads(c: Ctx, w: number, h: number, U: number, t: number, amount: number, leaf: string, deep: string, red: string, pale: string) {
  const n = Math.round(amount * 22)
  for (let i = 0; i < n; i++) {
    // Gather in two corners and leave the middle open.
    const corner = i % 2, r = U * lerp(4, 9.5, hash(i * 3.1 + 1)), reach = 0.42 * Math.sqrt(hash(i * 5.7 + 2)), ang = hash(i * 9.3 + 3) * 1.57
    const x = (corner ? w : 0) + (corner ? -1 : 1) * Math.cos(ang) * reach * w * 0.95 + Math.sin(t * 0.3 + i) * U * 0.6
    const y = (corner ? h : 0) + (corner ? -1 : 1) * Math.sin(ang) * reach * h * 1.25 + Math.cos(t * 0.26 + i * 2) * U * 0.6
    const a = hash(i * 7.9) * 6.28 + Math.sin(t * 0.17 + i) * 0.12
    const shape = () => { c.beginPath(); c.arc(0, 0, r, 0.2, 6.08); c.lineTo(r * 0.1, 0); c.closePath() }
    c.save(); c.translate(x + U * 1.3, y + U * 1.8); c.rotate(a); c.globalAlpha = 0.25; c.fillStyle = mix(deep, '#000000', 0.55); shape(); c.fill(); c.restore()
    c.save(); c.translate(x, y); c.rotate(a)
    c.fillStyle = mix(leaf, deep, hash(i * 2.2) * 0.35); shape(); c.fill()
    c.strokeStyle = mix(leaf, pale, 0.35); c.lineWidth = U * 0.16
    for (let q = 1; q < 10; q++) { const v = 0.2 + (q / 10) * 5.88; c.beginPath(); c.moveTo(0, 0); c.lineTo(Math.cos(v) * r * 0.88, Math.sin(v) * r * 0.88); c.stroke() }
    if (i % 5 === 1) for (let ring = 0; ring < 2; ring++) for (let q = 0; q < 8; q++) {
      c.save(); c.rotate((q / 8) * 6.283 + ring * 0.39); c.fillStyle = ring ? mix(pale, red, 0.12) : mix(pale, red, 0.4)
      const l = r * (ring ? 0.42 : 0.62); c.beginPath(); c.moveTo(0, 0); c.quadraticCurveTo(l * 0.5, -l * 0.42, l, 0); c.quadraticCurveTo(l * 0.5, l * 0.42, 0, 0); c.fill(); c.restore()
    }
    c.restore()
  }
}
