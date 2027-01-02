import { locale, t } from './i18n.ts'
import { validPhoto } from './photo.ts'
import { cleanName, serverName, validColor, type Control, type Door } from './rooms.ts'
import { readReactions, usual } from './reactions.ts'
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
  hide: 2,
  controls: ['next', 'list', 'smooth', 'full'],
  seek: 10,
  resume: true,
  fullscreen: false,
  autoNext: false,
  skipExtras: false,
  skipIntro: true,
  autoSkipIntro: false,
  autoSkipEnding: false,
  introWords: 'opening, intro, op',
  endingWords: 'ending, credit, crédit, cierre, ed',
  previewWords: 'preview, avance, next episode, próximo episodio, pv',
  recapWords: 'recap, resumen, anteriormente, previously',
  audio: 'jpn',
  subs: own in preferred ? own : 'auto',
  night: false,
  deband: 0,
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
  syncPercent: 80,
  manualSync: false,
  episodeAlerts: true,
  windowsAlerts: true,
  episodeTags: true,
  discord: false,
  discordCatalog: 'anilist',
  discordHidePaused: false,
  discordInvite: false,
  discordThumbs: false,
  discordUpload: false,
  thumbs: 'local',
  metadata: true,
  updates: true,
  mediaKeys: 'episode',
  announce: false,
  roomName: '',
  roomColor: '',
  roomPhoto: '',
  reactions: usual,
  roomServer: '',
  roomDoor: 'link' as Door,
  roomControl: 'everyone' as Control,
  keys: Object.fromEntries(shortcuts.map((s) => [s.id, s.key])) as Record<string, string>,
}
export type Settings = typeof defaults
export const speedMin = 0.5
export const speedMax = 2
export function playbackSpeed(value: number) {
  if (!Number.isFinite(value)) return defaults.speed
  return Math.max(speedMin, Math.min(speedMax, Math.round(value * 100) / 100))
}
// Each side of 1× occupies half the track, with a different speed per pixel.
export function speedPosition(speed: number) {
  const span = speed < 1 ? 1 - speedMin : speedMax - 1
  return 50 + ((speed - 1) / span) * 50
}
export function speedAtPosition(percent: number) {
  const span = percent < 50 ? 1 - speedMin : speedMax - 1
  return playbackSpeed(1 + ((percent - 50) / 50) * span)
}
export const clone = <T>(value: T): T => JSON.parse(JSON.stringify(value))
export const sections = {
  appearance: ['language', 'theme', 'skin', 'skinAuto', 'accent', 'size', 'hide', 'controls'],
  library: ['metadata', 'thumbs', 'spoilers', 'episodeAlerts', 'windowsAlerts', 'episodeTags'],
  playback: [
    'resume',
    'fullscreen',
    'autoNext',
    'skipExtras',
    'skipIntro',
    'autoSkipIntro',
    'autoSkipEnding',
    'introWords',
    'endingWords',
    'previewWords',
    'recapWords',
    'seek',
    'audio',
    'night',
    'remember',
    'speed',
    'volume',
    'mediaKeys',
    'announce',
  ],
  picture: ['deband', 'smooth', 'lossless', 'scale', 'tune', 'fps'],
  subtitles: [
    'subs',
    'subtitleSize',
    'subtitleColor',
    'subtitleBorder',
    'subtitleBack',
    'subtitleStyle',
  ],
  integrations: [
    'syncPercent',
    'manualSync',
    'discord',
    'discordCatalog',
    'discordHidePaused',
    'discordInvite',
    'discordThumbs',
    'discordUpload',
  ],
  shortcuts: ['keys'],
  about: ['updates'],
} satisfies Record<string, (keyof Settings)[]>
export type Section = keyof typeof sections
/** These are in Watch together, and restoring a section of Settings leaves them alone. */
export const roomSettings = [
  'roomName',
  'roomColor',
  'roomPhoto',
  'reactions',
  'roomServer',
  'roomDoor',
  'roomControl',
] satisfies (keyof Settings)[]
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
/** Saved shortcuts take precedence over defaults added in later versions. */
function withoutClashes(keys: Record<string, string>, saved: Record<string, string>) {
  for (const s of shortcuts) {
    if (s.id in saved) continue
    const taken = shortcuts.some((o) => o.where === s.where && o.id in saved && saved[o.id] === s.key)
    if (taken) keys[s.id] = ''
  }
  return keys
}
export function serializeSettings(settings: Settings): string {
  return JSON.stringify({ ...settings, settingsVersion: 1 })
}

export function readSettings(text: string | null): Settings {
  const base = clone(defaults)
  try {
    const saved = JSON.parse(text || '{}')
    // Older builds persisted the default too. Allow selecting 3 seconds again after migration.
    if (saved.settingsVersion == null && saved.hide === 3) delete saved.hide
    delete saved.settingsVersion
    for (const key of ['introWords', 'endingWords', 'previewWords', 'recapWords']) {
      if (typeof saved[key] !== 'string' || saved[key].length > 240) delete saved[key]
    }
    saved.speed = playbackSpeed(saved.speed)
    if (!Number.isInteger(saved.syncPercent) || saved.syncPercent < 10 || saved.syncPercent > 100)
      saved.syncPercent = base.syncPercent
    saved.discord = saved.discord === true
    saved.discordCatalog = saved.discordCatalog === 'mal' ? 'mal' : 'anilist'
    saved.skipExtras = saved.skipExtras === true
    saved.autoSkipIntro = saved.autoSkipIntro === true
    saved.autoSkipEnding = saved.autoSkipEnding === true
    saved.manualSync = saved.manualSync === true
    saved.episodeAlerts = saved.episodeAlerts !== false
    saved.windowsAlerts = saved.windowsAlerts !== false
    saved.episodeTags = saved.episodeTags !== false
    saved.discordHidePaused = saved.discordHidePaused === true
    saved.discordInvite = saved.discordInvite === true
    saved.discordThumbs = saved.discordThumbs === true
    saved.discordUpload = saved.discordUpload === true
    delete saved.discordId
    saved.roomName = cleanName(String(saved.roomName ?? ''))
    saved.roomServer = serverName(String(saved.roomServer ?? '')) ?? ''
    if (!validColor(saved.roomColor)) saved.roomColor = base.roomColor
    saved.reactions = readReactions(saved.reactions)
    if (!validPhoto(saved.roomPhoto)) saved.roomPhoto = base.roomPhoto
    if (saved.roomDoor !== 'ask') saved.roomDoor = base.roomDoor
    if (saved.roomControl !== 'host') saved.roomControl = base.roomControl
    // Version 0.1.0 stored automatic theme selection as a skin.
    if (saved.skin === 'auto') Object.assign(saved, { skin: base.skin, skinAuto: true })
    if (!(saved.skin in skins)) delete saved.skin
    const keys = withoutClashes({ ...base.keys, ...saved.keys }, saved.keys ?? {})
    return { ...base, ...saved, keys, tune: readTune(saved.tune) }
  } catch {
    return base
  }
}
