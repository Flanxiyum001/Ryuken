import os from 'node:os'
import { statfs } from 'node:fs/promises'
import type { SystemStats } from '../shared/types'

const sample = () => os.cpus().reduce((a, c) => {
  const t = Object.values(c.times).reduce((x, y) => x + y, 0)
  return { idle: a.idle + c.times.idle, total: a.total + t }
}, { idle: 0, total: 0 })

let last = sample(), at = 0, cached: SystemStats | null = null

export async function stats(): Promise<SystemStats> {
  if (cached && Date.now() - at < 900) return cached
  at = Date.now()
  const now = sample(), total = now.total - last.total
  const cpu = total > 0 ? 1 - (now.idle - last.idle) / total : 0
  last = now
  const d = await statfs(os.homedir()).catch(() => null)
  return (cached = {
    cpu, memory: 1 - os.freemem() / os.totalmem(), memoryTotalGb: os.totalmem() / 2 ** 30,
    disk: d ? 1 - d.bavail / d.blocks : 0, uptimeHours: os.uptime() / 3600,
  })
}
