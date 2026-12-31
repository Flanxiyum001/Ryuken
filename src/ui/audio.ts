/** Loudness by band, 0..1. The overlay calls listen() with system sound; without it, a slow idle swell. */
export const BANDS = 36
let node: AnalyserNode | null = null
let bins: Uint8Array<ArrayBuffer>

export async function listen() {
  const stream = await navigator.mediaDevices.getDisplayMedia({ video: true, audio: true })
  stream.getVideoTracks().forEach((t) => t.stop())
  if (!stream.getAudioTracks().length) return
  const ctx = new AudioContext()
  node = ctx.createAnalyser()
  node.fftSize = 2048
  node.smoothingTimeConstant = 0.78
  bins = new Uint8Array(node.frequencyBinCount)
  ctx.createMediaStreamSource(new MediaStream(stream.getAudioTracks())).connect(node)
}

export function levels(t: number): number[] {
  if (node) {
    node.getByteFrequencyData(bins)
    // Bands widen with pitch, the way ears hear it.
    const out = Array.from({ length: BANDS }, (_, i) => {
      const a = Math.floor(2 * Math.pow(300, i / BANDS)), b = Math.max(a + 1, Math.floor(2 * Math.pow(300, (i + 1) / BANDS)))
      let m = 0
      for (let k = a; k < b && k < bins.length; k++) m = Math.max(m, bins[k])
      return Math.pow(m / 255, 1.5)
    })
    if (Math.max(...out) > 0.03) return out
  }
  return Array.from({ length: BANDS }, (_, i) => {
    const x = i / (BANDS - 1)
    return Math.max(0.03, (0.18 + 0.16 * Math.sin(t * 1.1 + x * 7) + 0.12 * Math.sin(t * 1.9 - x * 13)) * Math.sin(x * Math.PI) ** 0.7)
  })
}
