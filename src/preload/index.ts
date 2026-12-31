import { contextBridge, ipcRenderer as ipc } from 'electron'
import type { Bridge } from '../shared/types'

const listen = (channel: string) => (fn: (v: any) => void) => {
  const f = (_e: unknown, v: unknown) => fn(v)
  ipc.on(channel, f)
  return () => { ipc.off(channel, f) }
}

const bridge: Bridge = {
  host: process.platform === 'win32' ? 'windows' : 'other',
  getState: () => ipc.invoke('getState'),
  dispatch: (op) => ipc.send('dispatch', op),
  onState: listen('state'),
  stats: () => ipc.invoke('stats'),
  media: () => ipc.invoke('media'),
  mediaKey: (k) => ipc.send('mediaKey', k),
  weather: (c, f) => ipc.invoke('weather', c, f),
  findCity: (n) => ipc.invoke('findCity', n),
  pickWallpaper: () => ipc.invoke('pickWallpaper'),
  pickPhoto: () => ipc.invoke('pickPhoto'),
  getClean: () => ipc.invoke('getClean'),
  setClean: (p) => ipc.invoke('setClean', p),
  window: (a) => ipc.send('window', a),
  hitTest: (o) => ipc.send('hitTest', o),
  wantKeyboard: (o) => ipc.send('wantKeyboard', o),
  onPointer: listen('pointer'),
  onPlay: listen('play'),
}
contextBridge.exposeInMainWorld('ryuken', bridge)
