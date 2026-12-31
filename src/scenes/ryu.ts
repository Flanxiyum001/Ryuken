import { Chain, hash, lerp, mix, smooth, turn } from './chain'
import type { Frame, Painter } from './engine'

type Ctx = CanvasRenderingContext2D

/** Banded clouds in the woodblock manner: stacked bars with round ends. */
function cloud(c: Ctx, x: number, y: number, s: number, seed: number, fill: string, line: string) {
  const bars = 3 + Math.floor(hash(seed) * 3)
  const rows = Array.from({ length: bars }, (_, i) => {
    const mid = 1 - Math.abs(i - (bars - 1) / 2) / bars
    const w = s * (1.1 + 2.4 * mid * (0.6 + 0.6 * hash(seed + i * 3.1)))
    return { x: x + (hash(seed + i * 7.7) - 0.5) * s * 1.5 - w / 2, y: y + i * s * 0.34, w }
  })
  const h = s * 0.4
  c.fillStyle = line
  for (const r of rows) { c.beginPath(); c.roundRect(r.x - s * 0.028, r.y - s * 0.028, r.w + s * 0.056, h + s * 0.056, h); c.fill() }
  c.fillStyle = fill
  for (const r of rows) { c.beginPath(); c.roundRect(r.x, r.y, r.w, h, h / 2); c.fill() }
  c.strokeStyle = line
  c.lineWidth = s * 0.022
  c.lineCap = 'round'
  for (const [i, r] of rows.entries()) {
    if (hash(seed + i * 2.3) < 0.35) continue
    const left = hash(seed + i * 5.9) > 0.5
    const cx = left ? r.x + h / 2 : r.x + r.w - h / 2, cy = r.y + h / 2, k = left ? -1 : 1
    c.beginPath()
    c.arc(cx, cy, h * 0.27, k > 0 ? -Math.PI / 2 : Math.PI * 1.5, k > 0 ? Math.PI * 0.75 : Math.PI * 0.25, k < 0)
    c.stroke()
    c.beginPath(); c.moveTo(cx, cy - h * 0.27); c.lineTo(cx - k * r.w * 0.34, cy - h * 0.27); c.stroke()
  }
}

/** Body radius along the dragon, 0 at the neck and 1 at the tail tip. */
const girth = (t: number) => (0.6 + 0.4 * smooth(0, 0.16, t)) * Math.pow(1 - smooth(0.3, 1.02, t), 0.8) + 0.05

export function createRyu(c: Ctx): Painter {
  let body: Chain | null = null
  let hx = 0, hy = 0, ha = 0, wander = 0, lw = 0, lh = 0

  return {
    draw({ w, h, t, dt, mx, my, input }: Frame) {
      const [sky, sun, skin, gold, cloudC] = input.colors
      const U = h / 100
      const n = Math.round(lerp(60, 130, input.params[1])), R = U * 4.4, gap = R * 0.5
      if (!body || lw !== w || lh !== h) {
        hx = w * 0.62; hy = h * 0.4; ha = 0.2
        body = new Chain(n, hx, hy, gap, 0.13)
        lw = w; lh = h
        for (let i = 0; i < 260; i++) step(1 / 30)
      }
      body.resize(n, gap)
      if (dt > 0) step(dt)

      function step(d: number) {
        wander += d
        // Circle the pointer rather than sit on it, so the body always has somewhere to go.
        const rx = w * 0.21, ry = h * 0.25
        const gx = lerp(w * 0.56, mx * w, 0.6) + Math.cos(wander * 0.42) * rx + Math.sin(wander * 0.23) * rx * 0.35
        const gy = lerp(h * 0.46, my * h, 0.7) + Math.sin(wander * 0.66) * ry
        const want = Math.atan2(gy - hy, gx - hx) + Math.sin(wander * 2.1) * 0.34
        ha += Math.max(-1.5, Math.min(1.5, turn(ha, want) * 2)) * d
        const v = h * 0.21 * d
        hx += Math.cos(ha) * v; hy += Math.sin(ha) * v
        body!.lead(hx, hy, ha)
      }

      const line = mix(skin, '#000000', 0.45)
      const lightSkin = mix(skin, sky, 0.28)

      c.fillStyle = sky
      c.fillRect(0, 0, w, h)
      const par = (mx - 0.5) * U
      // Sun, with the sky's own horizontal printing bands across it.
      const sx = w * 0.64 - par * 1.5, sy = h * 0.42, sr = h * 0.31
      c.fillStyle = sun
      c.beginPath(); c.arc(sx, sy, sr, 0, 7); c.fill()
      c.fillStyle = sky
      for (let i = 0; i < 6; i++) c.fillRect(sx - sr, sy + sr * (0.36 + i * 0.12), sr * 2, sr * (0.012 + i * 0.011))

      const many = Math.round(lerp(2, 15, input.params[2]))
      const drift = (i: number, front: boolean) => {
        const span = w + h * 0.9, v = front ? 1.5 : 0.7
        return ((((hash(i * 3.7) * span + t * U * v) % span) + span) % span) - h * 0.45 - par * (front ? 5 : 2)
      }
      const back = mix(cloudC, sky, 0.45), backLine = mix(sky, skin, 0.22)
      for (let i = 0; i < many; i++) cloud(c, drift(i, false), h * (0.06 + 0.8 * hash(i * 9.1)), U * (5 + 5 * hash(i * 1.9)), i + 20, back, backLine)

      dragon(c, body, R, t, { skin, lightSkin, gold, sun, line, cloudC })

      for (let i = 0; i < Math.ceil(many * 0.6); i++) {
        const low = i % 3 !== 0
        cloud(c, drift(i + 50, true), h * (low ? 0.8 + 0.14 * hash(i * 4.3) : 0.02 + 0.08 * hash(i * 6.1)), U * (9 + 8 * hash(i * 2.7)), i + 70, cloudC, mix(cloudC, skin, 0.55))
      }
    },
  }
}

interface Ink { skin: string; lightSkin: string; gold: string; sun: string; line: string; cloudC: string }

function dragon(c: Ctx, body: Chain, R: number, t: number, k: Ink) {
  const j = body.joints, n = j.length
  c.lineJoin = 'round'
  c.lineCap = 'round'

  const flame = (x: number, y: number, a: number, len: number, wid: number, curl: number, fill: string) => {
    c.save(); c.translate(x, y); c.rotate(a)
    c.beginPath(); c.moveTo(0, -wid)
    c.bezierCurveTo(len * 0.4, -wid * 1.4, len * 0.6, curl * len * 0.3 - wid * 0.5, len, curl * len * 0.55)
    c.bezierCurveTo(len * 0.55, curl * len * 0.42 + wid * 0.4, len * 0.3, wid * 1.3, 0, wid)
    c.closePath(); c.fillStyle = fill; c.fill()
    c.strokeStyle = k.line; c.lineWidth = R * 0.07; c.stroke()
    c.restore()
  }
  const leg = (i: number, side: number, swing: number) => {
    const p = j[i], r = R * girth(i / n)
    c.save(); c.translate(p.x, p.y); c.rotate(p.a); c.scale(1, side)
    c.translate(-r * 0.2, r * 0.6); c.rotate(1.75 + swing * 0.28)
    flame(R * 0.6, 0, 2.5, R * 1.7, R * 0.24, -0.6, k.gold)
    c.beginPath(); c.moveTo(0, -r * 0.62)
    c.quadraticCurveTo(R * 1.3, -R * 0.75, R * 1.75, -R * 0.2)
    c.lineTo(R * 1.55, R * 0.32); c.quadraticCurveTo(R * 0.7, R * 0.35, 0, r * 0.62); c.closePath()
    c.fillStyle = k.skin; c.fill(); c.strokeStyle = k.line; c.lineWidth = R * 0.1; c.stroke()
    c.translate(R * 1.62, 0); c.rotate(-0.95 - swing * 0.2)
    for (let q = -1; q <= 1; q++) {
      c.save(); c.rotate(q * 0.62)
      c.beginPath(); c.moveTo(0, -R * 0.26); c.quadraticCurveTo(R * 0.75, -R * 0.34, R * 0.95, 0); c.quadraticCurveTo(R * 0.6, R * 0.28, 0, R * 0.24); c.closePath()
      c.fillStyle = k.skin; c.fill(); c.lineWidth = R * 0.08; c.stroke()
      c.beginPath(); c.moveTo(R * 0.74, -R * 0.2); c.quadraticCurveTo(R * 1.25, -R * 0.2, R * 1.5, R * 0.18); c.quadraticCurveTo(R * 1.1, R * 0.14, R * 0.78, R * 0.18); c.closePath()
      c.fillStyle = k.cloudC; c.fill(); c.lineWidth = R * 0.06; c.stroke()
      c.restore()
    }
    c.restore()
  }

  // Tail plume.
  const end = j[n - 1]
  for (let q = -2; q <= 2; q++) flame(end.x, end.y, end.a + Math.PI + q * 0.3 + Math.sin(t * 2 + q) * 0.12, R * (3.4 - Math.abs(q) * 0.6), R * 0.26, q * 0.22 + Math.sin(t * 1.7) * 0.2, q % 2 ? k.sun : k.gold)

  const legs = new Map([[Math.round(n * 0.2), 0], [Math.round(n * 0.62), 2]])
  for (let i = n - 2; i >= 1; i--) {
    const p = j[i], q = j[i + 1], f = i / n, r = R * girth(f), r2 = R * girth((i + 1) / n)
    const phase = legs.get(i)
    if (phase !== undefined) { leg(i, 1, Math.sin(t * 1.6 + phase)); leg(i, -1, Math.sin(t * 1.6 + phase + 2.4)) }
    const nx = -Math.sin(p.a), ny = Math.cos(p.a), mx = -Math.sin(q.a), my = Math.cos(q.a)
    const o = R * 0.13
    const quad = (e: number) => {
      c.beginPath(); c.moveTo(q.x + mx * (r2 + e), q.y + my * (r2 + e)); c.lineTo(p.x + nx * (r + e), p.y + ny * (r + e))
      c.lineTo(p.x - nx * (r + e), p.y - ny * (r + e)); c.lineTo(q.x - mx * (r2 + e), q.y - my * (r2 + e)); c.closePath()
    }
    // Side frill sits under the body on every third joint.
    if (i % 3 === 0 && f < 0.95) for (const s of [1, -1]) flame(p.x + nx * r * 0.85 * s, p.y + ny * r * 0.85 * s, p.a + Math.PI - s * 0.75, r * 0.95 + R * 0.12, r * 0.2, s * 0.35, k.gold)
    quad(o); c.fillStyle = k.line; c.fill(); c.strokeStyle = k.line; c.lineWidth = 1; c.stroke()
  }
  for (let i = n - 2; i >= 1; i--) {
    // Back to front, each joint with its own outline, so the body reads where it crosses itself.
    const p = j[i], q = j[i + 1], f = i / n, r = R * girth(f), r2 = R * girth((i + 1) / n)
    const nx = -Math.sin(p.a), ny = Math.cos(p.a), mx = -Math.sin(q.a), my = Math.cos(q.a)
    c.strokeStyle = k.line; c.lineWidth = R * 0.26; c.lineCap = 'butt'
    for (const s of [1, -1]) { c.beginPath(); c.moveTo(q.x + mx * r2 * s, q.y + my * r2 * s); c.lineTo(p.x + nx * r * s, p.y + ny * r * s); c.stroke() }
    c.fillStyle = k.skin; c.strokeStyle = k.skin; c.lineWidth = 1
    c.beginPath(); c.moveTo(q.x + mx * r2, q.y + my * r2); c.lineTo(p.x + nx * r, p.y + ny * r); c.lineTo(p.x - nx * r, p.y - ny * r); c.lineTo(q.x - mx * r2, q.y - my * r2); c.closePath(); c.fill(); c.stroke()
    // Two rows of scales each side of the ridge, offset every other joint.
    c.lineCap = 'round'; c.strokeStyle = k.lightSkin; c.lineWidth = Math.max(1, R * 0.07)
    const across = i % 2 ? [-0.68, -0.24, 0.24, 0.68] : [-0.46, 0.46]
    for (const v of across) {
      c.beginPath()
      c.arc(p.x + nx * r * v, p.y + ny * r * v, r * 0.23, p.a + Math.PI * 0.55, p.a + Math.PI * 1.45)
      c.stroke()
    }
  }
  for (let i = n - 3; i >= 5; i -= 2) {
    const p = j[i], r = R * girth(i / n)
    c.save(); c.translate(p.x, p.y); c.rotate(p.a)
    c.beginPath(); c.moveTo(r * 0.42, 0); c.quadraticCurveTo(0, -r * 0.24, -r * 0.75, 0); c.quadraticCurveTo(0, r * 0.24, r * 0.42, 0)
    c.fillStyle = k.gold; c.fill()
    c.restore()
  }

  head(c, j[0].x, j[0].y, j[0].a, R, t, k, flame)
}

function head(c: Ctx, x: number, y: number, a: number, R: number, t: number, k: Ink,
  flame: (x: number, y: number, a: number, len: number, wid: number, curl: number, fill: string) => void) {
  c.save(); c.translate(x, y); c.rotate(a); c.scale(1.22, 1.22)
  const both = (f: () => void) => { for (const s of [1, -1]) { c.save(); c.scale(1, s); f(); c.restore() } }

  // Mane streaming back over the neck.
  for (let i = 7; i >= 0; i--) {
    const u = i / 7
    both(() => flame(R * (0.2 - u * 0.3), R * (0.95 - u * 0.75), Math.PI - 0.95 + u * 0.8 + Math.sin(t * 2.2 + i) * 0.09, R * (2 + u * 1.1), R * 0.27, 0.34 + 0.12 * Math.sin(t * 1.8 + i), i % 2 ? k.sun : k.gold))
  }
  // Antlers.
  both(() => {
    for (const [col, wide] of [[k.line, 0.44], [k.cloudC, 0.26]] as const) {
      c.strokeStyle = col; c.lineWidth = R * wide
      c.beginPath(); c.moveTo(R * 0.35, R * 0.42); c.bezierCurveTo(-R * 0.4, R * 0.9, -R * 0.9, R * 1.5, -R * 2.1, R * 1.55); c.stroke()
      c.beginPath(); c.moveTo(-R * 0.75, R * 1.18); c.quadraticCurveTo(-R * 0.95, R * 1.85, -R * 1.55, R * 2.1); c.stroke()
    }
  })
  // Ears.
  both(() => flame(R * 0.3, R * 0.85, 2.05, R * 1.2, R * 0.22, 0.3, k.skin))
  // Skull and snout in one outline.
  const skull = () => {
    c.beginPath(); c.moveTo(-R * 0.55, 0)
    c.bezierCurveTo(-R * 0.6, R * 0.95, R * 0.2, R * 1.2, R * 0.75, R * 0.98)
    c.bezierCurveTo(R * 1.15, R * 0.82, R * 1.35, R * 0.52, R * 1.8, R * 0.55)
    c.bezierCurveTo(R * 2.15, R * 0.82, R * 2.75, R * 0.62, R * 2.75, 0)
    c.bezierCurveTo(R * 2.75, -R * 0.62, R * 2.15, -R * 0.82, R * 1.8, -R * 0.55)
    c.bezierCurveTo(R * 1.35, -R * 0.52, R * 1.15, -R * 0.82, R * 0.75, -R * 0.98)
    c.bezierCurveTo(R * 0.2, -R * 1.2, -R * 0.6, -R * 0.95, -R * 0.55, 0); c.closePath()
  }
  skull(); c.fillStyle = k.skin; c.fill(); c.strokeStyle = k.line; c.lineWidth = R * 0.14; c.stroke()
  // Fangs, brows, eyes, nostrils.
  both(() => {
    c.fillStyle = k.cloudC; c.strokeStyle = k.line; c.lineWidth = R * 0.06
    c.beginPath(); c.moveTo(R * 1.75, R * 0.56); c.lineTo(R * 2, R * 1.02); c.lineTo(R * 2.12, R * 0.68); c.closePath(); c.fill(); c.stroke()
    c.beginPath(); c.ellipse(R * 0.86, R * 0.56, R * 0.35, R * 0.23, 0.38, 0, 7); c.fill(); c.stroke()
    c.fillStyle = k.line; c.beginPath(); c.arc(R * 0.97, R * 0.57, R * 0.12, 0, 7); c.fill()
    flame(R * 1.28, R * 0.32, Math.PI - 0.42, R * 1.35, R * 0.15, 0.3, k.gold)
    c.fillStyle = k.line; c.beginPath(); c.ellipse(R * 2.36, R * 0.27, R * 0.17, R * 0.09, -0.5, 0, 7); c.fill()
    c.strokeStyle = k.lightSkin; c.lineWidth = R * 0.07
    for (let i = 0; i < 3; i++) { c.beginPath(); c.arc(R * (1.45 + i * 0.24), 0, R * (0.3 + i * 0.03), 0.25, 1.1); c.stroke() }
  })
  c.fillStyle = k.gold
  c.beginPath(); c.moveTo(R * 0.55, 0); c.lineTo(R * 0.12, R * 0.24); c.lineTo(-R * 0.42, 0); c.lineTo(R * 0.12, -R * 0.24); c.closePath(); c.fill()
  // Whiskers.
  both(() => {
    for (const [col, wide] of [[k.line, 0.2], [k.gold, 0.11]] as const) {
      c.strokeStyle = col; c.lineWidth = R * wide
      const s1 = Math.sin(t * 1.9), s2 = Math.cos(t * 1.5)
      c.beginPath(); c.moveTo(R * 2.4, R * 0.62)
      c.bezierCurveTo(R * 3.5, R * (1.5 + s1 * 0.3), R * 1.8, R * (2.7 + s2 * 0.5), R * 0.2, R * (2.5 + s1 * 0.6))
      c.bezierCurveTo(-R * 0.8, R * (2.35 + s1 * 0.6), -R * 1.6, R * (2.8 + s2 * 0.6), -R * 2.3, R * (3.3 + s1 * 0.5)); c.stroke()
    }
  })
  c.restore()
}
