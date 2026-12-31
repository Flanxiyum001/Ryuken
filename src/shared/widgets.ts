import type { Widget, WidgetType, Material, WidgetOptions } from './types'

export const WIDGETS: Record<WidgetType, { name: string; about: string; w: number; h: number; material: Material; options: WidgetOptions }> = {
  clock: { name: 'Clock', about: 'Four faces, from poster to pixel', w: 400, h: 300, material: 'bare', options: { face: 'poster' } },
  calendar: { name: 'Calendar', about: 'This month at a glance', w: 280, h: 300, material: 'solid', options: {} },
  weather: { name: 'Weather', about: 'Now and the next hours', w: 300, h: 220, material: 'solid', options: {} },
  system: { name: 'System', about: 'Processor, memory and disk', w: 300, h: 190, material: 'contrast', options: {} },
  media: { name: 'Now playing', about: 'Whatever Windows is playing', w: 360, h: 130, material: 'solid', options: {} },
  sound: { name: 'Sound', about: 'Moves with your speakers', w: 460, h: 150, material: 'bare', options: {} },
  note: { name: 'Note', about: 'Click it and type', w: 260, h: 240, material: 'solid', options: { text: '' } },
  tasks: { name: 'Tasks', about: 'A short list for today', w: 280, h: 300, material: 'solid', options: { tasks: [] } },
  focus: { name: 'Focus', about: 'A timer that fills up', w: 220, h: 240, material: 'contrast', options: { minutes: 25 } },
  photo: { name: 'Photo', about: 'One picture you like', w: 240, h: 300, material: 'solid', options: {} },
}

export const uid = () => Math.random().toString(36).slice(2, 10)

export function makeWidget(type: WidgetType, fx = 0.5, fy = 0.5, extra: Partial<Widget> = {}): Widget {
  const d = WIDGETS[type]
  return { id: uid(), type, fx, fy, scale: 1, material: d.material, ...extra, options: { ...d.options, ...extra.options } }
}

/** Widgets are drawn for a 1500 by 850 desktop and scaled to fit others, so layouts never collide on small screens. */
export const layoutZoom = (w: number, h: number) => Math.min(1.6, Math.max(0.55, Math.min(w / 1500, h / 850)))
