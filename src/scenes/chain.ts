/** A spine: each joint is dragged along by the one ahead of it. */
export interface Joint { x: number; y: number; a: number }

export class Chain {
  joints: Joint[]
  constructor(n: number, x: number, y: number, private gap: number, private bend = 0.2) {
    this.joints = Array.from({ length: n }, (_, i) => ({ x: x - i * gap, y, a: 0 }))
  }
  resize(n: number, gap: number) {
    this.gap = gap
    while (this.joints.length > n) this.joints.pop()
    while (this.joints.length < n) this.joints.push({ ...this.joints[this.joints.length - 1] })
  }
  lead(x: number, y: number, a: number) {
    const j = this.joints
    j[0].x = x; j[0].y = y; j[0].a = a
    for (let i = 1; i < j.length; i++) {
      const p = j[i - 1], q = j[i]
      let ang = Math.atan2(p.y - q.y, p.x - q.x)
      // Limit the bend so the body curves instead of folding.
      const d = turn(p.a, ang)
      if (Math.abs(d) > this.bend) ang = p.a + Math.sign(d) * this.bend
      q.a = ang
      q.x = p.x - Math.cos(ang) * this.gap
      q.y = p.y - Math.sin(ang) * this.gap
    }
  }
}

/** Shortest signed turn from a to b. */
export const turn = (a: number, b: number) => Math.atan2(Math.sin(b - a), Math.cos(b - a))
export const lerp = (a: number, b: number, t: number) => a + (b - a) * t
export const smooth = (a: number, b: number, x: number) => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)))
  return t * t * (3 - 2 * t)
}
export const hash = (n: number) => { const s = Math.sin(n * 127.1) * 43758.5453; return s - Math.floor(s) }

export function mix(a: string, b: string, t: number): string {
  const x = parseInt(a.slice(1), 16), y = parseInt(b.slice(1), 16)
  const ch = (s: number) => Math.round(lerp((x >> s) & 255, (y >> s) & 255, t))
  return `#${((1 << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)).toString(16).slice(1)}`
}
