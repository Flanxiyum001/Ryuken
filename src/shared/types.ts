export type SceneId =
  | 'ryu' | 'tide' | 'papercut' | 'koi' | 'rain' | 'valley' | 'silk' | 'mercury' | 'train'

export type WidgetType =
  | 'clock' | 'calendar' | 'weather' | 'system' | 'media' | 'sound' | 'note' | 'tasks' | 'focus' | 'photo'

/** solid: filled with the scene's panel colour. contrast: filled with its ink. bare: no backing. */
export type Material = 'solid' | 'contrast' | 'bare'

export interface Task { id: string; text: string; done: boolean }

export interface WidgetOptions {
  face?: 'poster' | 'dial' | 'words' | 'pixel'
  text?: string
  tasks?: Task[]
  minutes?: number
  photo?: string
}

export interface Widget {
  id: string
  type: WidgetType
  /** Position as a fraction of the free space, so layouts survive any screen size. */
  fx: number
  fy: number
  scale: number
  material: Material
  options: WidgetOptions
}

export interface City { name: string; lat: number; lon: number }

export interface Settings {
  fps: 30 | 60
  pauseWhenCovered: boolean
  pauseOnBattery: boolean
  autostart: boolean
  rotate: 'never' | 'hour' | 'day'
  clock24: boolean
  fahrenheit: boolean
  city: City | null
}

export interface CleanDesktop { hideIcons: boolean; hideTaskbar: boolean; darkMode: boolean }

export interface CustomWallpaper { path: string; url: string; kind: 'image' | 'video'; name: string }

export interface State {
  version: 1
  scene: SceneId | 'custom'
  variants: Partial<Record<SceneId, number>>
  params: Partial<Record<SceneId, number[]>>
  custom: CustomWallpaper | null
  widgets: Widget[]
  wallpaperOn: boolean
  widgetsOn: boolean
  locked: boolean
  paused: boolean
  settings: Settings
}

export type Op =
  | { set: Partial<Omit<State, 'version'>> }
  | { widget: string; patch: Partial<Omit<Widget, 'id' | 'type'>> }
  | { add: Widget }
  | { remove: string }

export interface SystemStats { cpu: number; memory: number; memoryTotalGb: number; disk: number; uptimeHours: number }
export interface MediaInfo { title: string; artist: string; playing: boolean; app: string }
export interface WeatherNow { temp: number; high: number; low: number; code: number; wind: number; isDay: boolean; hours: { hour: number; temp: number }[] }

export interface PointerFrame { x: number; y: number; click: boolean }

/** Everything a window can ask of the host. The browser demo ships its own version. */
export interface Bridge {
  host: 'windows' | 'other' | 'demo'
  getState(): Promise<State>
  dispatch(op: Op): void
  onState(fn: (s: State) => void): () => void
  stats(): Promise<SystemStats>
  media(): Promise<MediaInfo | null>
  mediaKey(key: 'play' | 'next' | 'prev'): void
  weather(city: City, fahrenheit: boolean): Promise<WeatherNow>
  findCity(name: string): Promise<City[]>
  pickWallpaper(): Promise<CustomWallpaper | null>
  pickPhoto(): Promise<string | null>
  getClean(): Promise<CleanDesktop | null>
  setClean(patch: Partial<CleanDesktop>): Promise<CleanDesktop | null>
  window(action: 'close' | 'minimize' | 'maximize'): void
  /** Overlay only: whether the pointer is over a widget, and whether it needs the keyboard. */
  hitTest(over: boolean): void
  wantKeyboard(want: boolean): void
  /** Wallpaper only. */
  onPointer(fn: (p: PointerFrame) => void): () => void
  onPlay(fn: (playing: boolean) => void): () => void
}

declare global {
  interface Window { ryuken: Bridge }
}
