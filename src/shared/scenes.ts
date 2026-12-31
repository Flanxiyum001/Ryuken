import type { SceneId, State, Widget, WidgetType } from './types'

export interface UiColors { bg: string; panel: string; ink: string; accent: string; onAccent: string }
export interface Variant { name: string; c: [string, string, string, string, string]; ui: UiColors; /** Text set straight on the wallpaper, when `ui.ink` would sink into it. */ bare?: string }
export interface Param { label: string; value: number }
export type LookItem = [WidgetType, number, number, Partial<Widget>?]
export interface SceneInfo { id: SceneId; name: string; about: string; variants: Variant[]; params: Param[]; look: LookItem[] }

const ui = (bg: string, panel: string, ink: string, accent: string, onAccent: string): UiColors => ({ bg, panel, ink, accent, onAccent })

/** Colours in `c` feed the artwork; `ui` colours the widgets and the hub, so both always match the wallpaper. */
export const SCENES: Record<SceneId, SceneInfo> = {
  ryu: {
    id: 'ryu', name: 'Ryū', about: 'A dragon that follows your pointer through the clouds.',
    params: [{ label: 'Speed', value: 0.5 }, { label: 'Length', value: 0.6 }, { label: 'Clouds', value: 0.6 }],
    variants: [
      { name: 'Celadon', c: ['#9cc4b2', '#e0432c', '#16264a', '#f0b73c', '#f3efe2'], ui: ui('#b9d5c7', '#e9f1ea', '#14213f', '#d83a24', '#ffffff') },
      { name: 'Midnight', c: ['#1b2157', '#f3dca0', '#e1503a', '#f3c65a', '#39459a'], ui: ui('#1f2660', '#2c3679', '#f7ecd0', '#f0684f', '#1b2157') },
      { name: 'Gold leaf', c: ['#dba637', '#a81f1c', '#0f3d3e', '#ee6a3b', '#f6dfa0'], ui: ui('#e5b956', '#f7e2a8', '#0d3233', '#a81f1c', '#ffffff') },
    ],
    look: [['clock', 0.09, 0.06], ['weather', 0.97, 0.06], ['tasks', 0.97, 0.52, { options: { tasks: [
      { id: 'a', text: 'Pick a scene', done: true }, { id: 'b', text: 'Drag a widget somewhere', done: false }, { id: 'c', text: 'Hide the desktop icons', done: false }] } }], ['media', 0.09, 0.94]],
  },
  tide: {
    id: 'tide', name: 'Tide', about: 'Seigaiha waves, every scale rising on its own.',
    params: [{ label: 'Speed', value: 0.4 }, { label: 'Scale size', value: 0.5 }, { label: 'Swell', value: 0.6 }],
    variants: [
      { name: 'Indigo', c: ['#173a8c', '#2f6fd0', '#eaf2f4', '#e8573f', '#0f2560'], ui: ui('#a9c6ee', '#eaf2f4', '#10265f', '#e04a31', '#ffffff'), bare: '#ffffff' },
      { name: 'Coral', c: ['#ef6a5a', '#f79d84', '#fff1e4', '#1f5f6b', '#c23f45'], ui: ui('#f7a592', '#fff1e4', '#5a1524', '#17606c', '#ffffff') },
      { name: 'Matcha', c: ['#4f7d43', '#8fb35f', '#f4f3d9', '#e79a2d', '#2c5236'], ui: ui('#8fb35f', '#f4f3d9', '#1f3d29', '#2c5236', '#ffffff'), bare: '#fffce0' },
    ],
    look: [['clock', 0.5, 0.42, { material: 'solid', scale: 1.25 }], ['sound', 0.5, 0.93, { material: 'solid' }]],
  },
  papercut: {
    id: 'papercut', name: 'Papercut', about: 'Stacked paper, cut into slow islands.',
    params: [{ label: 'Speed', value: 0.35 }, { label: 'Layers', value: 0.5 }, { label: 'Depth', value: 0.6 }],
    variants: [
      { name: 'Lagoon', c: ['#0b4f6c', '#1a8f9c', '#7fd1b9', '#f6e8b1', '#f28f5b'], ui: ui('#7fd1b9', '#f6edc6', '#083a50', '#e5703a', '#ffffff') },
      { name: 'Plum', c: ['#3b1445', '#7a2a68', '#c94f7c', '#f59a86', '#fde2b8'], ui: ui('#f3a48f', '#fde6cf', '#3b1445', '#c13e6e', '#ffffff') },
      { name: 'Snow', c: ['#c3cfdd', '#d6dfe9', '#e6ecf2', '#f3f6f9', '#ffffff'], ui: ui('#d6dfe9', '#ffffff', '#24344c', '#2a5bd7', '#ffffff') },
    ],
    look: [['clock', 0.09, 0.92, { options: { face: 'words' } }], ['calendar', 0.97, 0.06], ['focus', 0.97, 0.9]],
  },
  koi: {
    id: 'koi', name: 'Koi', about: 'A pond that ripples when you click the desktop.',
    params: [{ label: 'Speed', value: 0.45 }, { label: 'Fish', value: 0.5 }, { label: 'Lily pads', value: 0.5 }],
    variants: [
      { name: 'Deep pool', c: ['#0e5a5e', '#1d8078', '#f6f1e6', '#ee5a2c', '#5fa861'], ui: ui('#8cc9bb', '#f1f3e6', '#0b3b40', '#e04c1e', '#ffffff'), bare: '#f6f1e6' },
      { name: 'Lilac', c: ['#8d86c9', '#b5addf', '#fffaf3', '#f0688a', '#5f9e8f'], ui: ui('#bdb6e6', '#fbf7ff', '#2f2a63', '#d2416a', '#ffffff') },
      { name: 'Ink', c: ['#d8dcd6', '#eceee8', '#22262b', '#d3352b', '#7d8a80'], ui: ui('#d8dcd6', '#f7f8f4', '#1d2126', '#c92d24', '#ffffff') },
    ],
    look: [['note', 0.09, 0.08, { options: { text: 'Click the water.' } }], ['clock', 0.96, 0.9, { options: { face: 'dial' } }]],
  },
  rain: {
    id: 'rain', name: 'Night bus', about: 'Rain on the window, city lights behind it.',
    params: [{ label: 'Speed', value: 0.5 }, { label: 'Rain', value: 0.6 }, { label: 'Lights', value: 0.6 }],
    variants: [
      { name: 'Downtown', c: ['#101b3d', '#2b3f7e', '#ff9d4d', '#ff4f6d', '#6fd3ff'], ui: ui('#1a2751', '#26366a', '#f4efe6', '#ffa257', '#101b3d') },
      { name: 'Garden', c: ['#0d3331', '#23665a', '#ffd97a', '#8ee09b', '#f27f63'], ui: ui('#15443f', '#1f5a51', '#f6f1db', '#ffd06a', '#0d3331') },
      { name: 'Neon', c: ['#2a0f4a', '#5b1f86', '#ff5fc8', '#5ce1ff', '#ffd23f'], ui: ui('#381560', '#4d2180', '#fbeaff', '#ff74cf', '#2a0f4a') },
    ],
    look: [['clock', 0.5, 0.4, { scale: 1.2, options: { face: 'pixel' } }], ['media', 0.5, 0.92, { material: 'bare' }]],
  },
  valley: {
    id: 'valley', name: 'Valley', about: 'Ridge after ridge, with weather between them.',
    params: [{ label: 'Speed', value: 0.35 }, { label: 'Sun height', value: 0.55 }, { label: 'Mist', value: 0.55 }],
    variants: [
      { name: 'First light', c: ['#6fa3c7', '#f9c9a4', '#8fa6c4', '#23405f', '#fff0c9'], ui: ui('#f4c6a8', '#fdeadb', '#1f3a57', '#c7492f', '#ffffff') },
      { name: 'Ember', c: ['#5c2a6b', '#ff8a4c', '#a5456b', '#2c1440', '#ffe07a'], ui: ui('#f79a6c', '#ffdfbd', '#331646', '#5c2a6b', '#ffffff'), bare: '#ffeac4' },
      { name: 'Moonrise', c: ['#10244d', '#4d7aa8', '#38598a', '#0a1833', '#f4f1dd'], ui: ui('#1c386b', '#2a4c85', '#eef2e6', '#f0dc92', '#10244d') },
    ],
    look: [['clock', 0.5, 0.16], ['weather', 0.09, 0.92, { material: 'bare' }], ['calendar', 0.97, 0.9]],
  },
  silk: {
    id: 'silk', name: 'Silk', about: 'Heavy cloth, folding in no hurry.',
    params: [{ label: 'Speed', value: 0.35 }, { label: 'Folds', value: 0.5 }, { label: 'Sheen', value: 0.6 }],
    variants: [
      { name: 'Cinnabar', c: ['#7d0f1f', '#d92f2f', '#ff8a66', '#ffd9c2', '#4a0716'], ui: ui('#f59a83', '#ffe6da', '#4a0716', '#a8182a', '#ffffff'), bare: '#ffe6d8' },
      { name: 'Oyster', c: ['#a79fae', '#d9d0d4', '#f3e9e4', '#ffffff', '#857b91'], ui: ui('#d9d0d4', '#faf5f3', '#39304a', '#7a4fb0', '#ffffff') },
      { name: 'Peacock', c: ['#053f56', '#087f8c', '#3bceac', '#d8fff0', '#042a40'], ui: ui('#6fd2bb', '#d8fff0', '#043144', '#066b78', '#ffffff'), bare: '#d8fff0' },
    ],
    look: [['clock', 0.5, 0.5, { scale: 1.4 }]],
  },
  mercury: {
    id: 'mercury', name: 'Mercury', about: 'Liquid metal that reaches for the pointer.',
    params: [{ label: 'Speed', value: 0.4 }, { label: 'Pull', value: 0.6 }, { label: 'Colour', value: 0.5 }],
    variants: [
      { name: 'Studio', c: ['#c9ccd4', '#f2f3f6', '#3a4356', '#ff6a3d', '#5a8cff'], ui: ui('#d3d6de', '#f6f7f9', '#262d3d', '#d9481c', '#ffffff') },
      { name: 'Candy', c: ['#ffb3c7', '#ffe3ea', '#8a2f6b', '#ffcf3f', '#4fd0e0'], ui: ui('#ffb3c7', '#fff0f4', '#5c1a47', '#b3246f', '#ffffff') },
      { name: 'Eclipse', c: ['#241a52', '#5a45b8', '#0d0828', '#ff7ac0', '#66e0ff'], ui: ui('#33266d', '#453593', '#f2edff', '#ff92cc', '#241a52') },
    ],
    look: [['clock', 0.09, 0.08], ['system', 0.96, 0.92, { material: 'solid' }]],
  },
  train: {
    id: 'train', name: 'Last train', about: 'A city across the water, still awake.',
    params: [{ label: 'Speed', value: 0.4 }, { label: 'Lit windows', value: 0.5 }, { label: 'Moon size', value: 0.5 }],
    variants: [
      { name: 'Blue hour', c: ['#24407f', '#f29b8b', '#1c2c5c', '#ffd98a', '#fff3d6'], ui: ui('#334d8c', '#46619f', '#fff1dd', '#ffc56e', '#1c2c5c') },
      { name: 'Teal', c: ['#0f4d58', '#8fd0b8', '#0b3340', '#ffcf70', '#f8f5dc'], ui: ui('#1b626b', '#2b7980', '#f5f6e2', '#ffcf70', '#0b3340') },
      { name: 'Rose', c: ['#a8406a', '#ffc08f', '#4a1c4e', '#fff0a8', '#fff6dc'], ui: ui('#f2a08f', '#ffe2cc', '#4a1c4e', '#a03163', '#ffffff'), bare: '#fff3d6' },
    ],
    look: [['clock', 0.5, 0.08], ['sound', 0.5, 0.96], ['system', 0.09, 0.94]],
  },
}

export const SCENE_LIST = Object.values(SCENES)
export const isScene = (id: unknown): id is SceneId => typeof id === 'string' && Object.hasOwn(SCENES, id)

export const sceneParams = (s: State, id: SceneId) => {
  const saved = s.params[id] ?? []
  return SCENES[id].params.map((p, i) => saved[i] ?? p.value)
}
export const sceneVariant = (s: State, id: SceneId) => SCENES[id].variants[s.variants[id] ?? 0] ?? SCENES[id].variants[0]

/** A file of the user's own has no palette, so it borrows a neutral one. */
export const uiColors = (s: State): UiColors =>
  s.scene === 'custom' ? SCENES.papercut.variants[2].ui : sceneVariant(s, s.scene).ui

export const bareInk = (s: State) =>
  s.scene === 'custom' ? '#ffffff' : sceneVariant(s, s.scene).bare ?? uiColors(s).ink

export function nextScene(s: State): SceneId {
  const i = SCENE_LIST.findIndex((x) => x.id === s.scene)
  return SCENE_LIST[(i + 1) % SCENE_LIST.length].id
}
