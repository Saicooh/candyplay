import { locale, t } from './i18n.ts'
import { shortcuts } from './shortcuts.ts'
import { code, preferred } from './tracks.ts'
import { readTune } from './tuning.ts'

export const skins: Record<string, string> = {
  midnight: t('skins.midnight'),
  sakura: 'Sakura',
  candy: 'Candy Pop',
  manga: 'Manga',
}
const own = code(locale)
export const defaults = {
  language: 'auto',
  theme: 'dark',
  skin: 'midnight',
  skinAuto: false,
  accent: '#ff79a6',
  size: 100,
  hide: 3,
  controls: ['next', 'smooth', 'full'],
  seek: 10,
  resume: true,
  fullscreen: false,
  autoNext: false,
  skipIntro: true,
  audio: 'jpn',
  // Los subtítulos, en el idioma de Candyplay
  subs: own in preferred ? own : 'auto',
  subtitleSize: 50,
  subtitleColor: '#ffffff',
  subtitleBorder: '#000000',
  subtitleBack: false,
  subtitleStyle: true,
  remember: true,
  smooth: false,
  lossless: true,
  scale: 'off',
  tune: readTune(),
  fps: false,
  speed: 1,
  volume: 80,
  spoilers: true,
  discord: false,
  discordHidePaused: false,
  thumbs: 'local',
  metadata: true,
  updates: true,
  mediaKeys: 'episode',
  announce: false,
  keys: Object.fromEntries(shortcuts.map((s) => [s.id, s.key])) as Record<string, string>,
}
export type Settings = typeof defaults
export const clone = <T>(value: T): T => JSON.parse(JSON.stringify(value))
/** Ajustes de cada sección. «Restablecer» solo cambia los suyos. */
export const sections = {
  appearance: ['language', 'theme', 'skin', 'skinAuto', 'accent', 'size', 'hide', 'controls'],
  library: ['metadata', 'updates'],
  playback: [
    'resume',
    'fullscreen',
    'autoNext',
    'skipIntro',
    'spoilers',
    'discord',
    'discordHidePaused',
    'seek',
    'audio',
    'remember',
    'smooth',
    'lossless',
    'scale',
    'tune',
    'fps',
    'speed',
    'volume',
    'thumbs',
    'mediaKeys',
    'announce',
  ],
  subtitles: [
    'subs',
    'subtitleSize',
    'subtitleColor',
    'subtitleBorder',
    'subtitleBack',
    'subtitleStyle',
  ],
  shortcuts: ['keys'],
} satisfies Record<string, (keyof Settings)[]>
export type Section = keyof typeof sections
export const accents = ['#ff79a6', '#aa80f6', '#579aff', '#28b5ad', '#ff834d']
export const controlNames: Record<string, string> = {
  next: t('controls.next'),
  smooth: t('controls.smooth'),
  speed: t('controls.speed'),
  full: t('controls.full'),
  shot: t('controls.shot'),
  list: t('controls.list'),
  float: t('controls.float'),
}
/** Una acción nueva no le quita la tecla a otra que el usuario ya haya cambiado. */
function withoutClashes(keys: Record<string, string>, saved: Record<string, string>) {
  for (const s of shortcuts) {
    if (s.id in saved) continue
    const taken = shortcuts.some((o) => o.where === s.where && o.id in saved && saved[o.id] === s.key)
    if (taken) keys[s.id] = ''
  }
  return keys
}
export function readSettings(text: string | null): Settings {
  const base = clone(defaults)
  try {
    const saved = JSON.parse(text || '{}')
    saved.discord = saved.discord === true
    saved.discordHidePaused = saved.discordHidePaused === true
    delete saved.discordId
    // En la 0.1.0 seguir el tema era una skin más.
    if (saved.skin === 'auto') Object.assign(saved, { skin: base.skin, skinAuto: true })
    if (!(saved.skin in skins)) delete saved.skin
    const keys = withoutClashes({ ...base.keys, ...saved.keys }, saved.keys ?? {})
    return { ...base, ...saved, keys, tune: readTune(saved.tune) }
  } catch {
    return base
  }
}
