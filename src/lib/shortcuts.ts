import { t } from './i18n.ts'

export type Shortcut = { id: string; name: string; where: 'library' | 'video'; key: string }
/** Las teclas usan los nombres de mpv, que recibe tal cual las del vídeo. */
const actions = [
  { id: 'search', where: 'library', key: 'Ctrl+k' },
  { id: 'open', where: 'library', key: 'Ctrl+o' },
  { id: 'folder', where: 'library', key: 'Ctrl+O' },
  { id: 'pause', where: 'video', key: 'SPACE' },
  { id: 'back', where: 'video', key: 'LEFT' },
  { id: 'forward', where: 'video', key: 'RIGHT' },
  { id: 'louder', where: 'video', key: 'UP' },
  { id: 'quieter', where: 'video', key: 'DOWN' },
  { id: 'mute', where: 'video', key: 'm' },
  { id: 'tracks', where: 'video', key: 's' },
  { id: 'next', where: 'video', key: 'n' },
  { id: 'list', where: 'video', key: 'l' },
  { id: 'intro', where: 'video', key: 'o' },
  { id: 'marks', where: 'video', key: 'k' },
  { id: 'phrase', where: 'video', key: 'p' },
  { id: 'again', where: 'video', key: 'a' },
  { id: 'smooth', where: 'video', key: 'i' },
  { id: 'compare', where: 'video', key: 'r' },
  { id: 'scale', where: 'video', key: 'e' },
  { id: 'full', where: 'video', key: 'f' },
  { id: 'float', where: 'video', key: 'w' },
  { id: 'shot', where: 'video', key: 'c' },
  { id: 'defect', where: 'video', key: 'b' },
  { id: 'time', where: 'video', key: 't' },
  { id: 'hide', where: 'video', key: 'h' },
  { id: 'diagnosis', where: 'video', key: 'd' },
  { id: 'help', where: 'video', key: 'F1' },
  { id: 'quit', where: 'video', key: 'q' },
] as const
export const shortcuts: Shortcut[] = actions.map((s) => ({ ...s, name: t(`shortcuts.${s.id}`) }))
const special: Record<string, string> = {
  ' ': 'SPACE',
  '#': 'SHARP',
  ArrowLeft: 'LEFT',
  ArrowRight: 'RIGHT',
  ArrowUp: 'UP',
  ArrowDown: 'DOWN',
  PageUp: 'PGUP',
  PageDown: 'PGDWN',
  Home: 'HOME',
  End: 'END',
  Insert: 'INS',
  Delete: 'DEL',
  Backspace: 'BS',
}
type KeyPress = Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'altKey' | 'shiftKey'>
/** Nombre de la tecla pulsada, o vacío si solo es un modificador o está reservada. */
export function keyName(e: KeyPress) {
  let base = special[e.key] ?? ''
  const named = base && base !== 'SHARP'
  if (!base && [...e.key].length === 1) base = e.shiftKey ? e.key.toUpperCase() : e.key.toLowerCase()
  if (!base && /^F\d+$/.test(e.key)) base = e.key
  if (!base) return ''
  const shift = e.shiftKey && (named || base.length > 1)
  return (e.ctrlKey ? 'Ctrl+' : '') + (e.altKey ? 'Alt+' : '') + (shift ? 'Shift+' : '') + base
}
const caps: Record<string, string> = {
  SPACE: t('keys.space'),
  SHARP: '#',
  LEFT: '←',
  RIGHT: '→',
  UP: '↑',
  DOWN: '↓',
  PGUP: t('keys.pageUp'),
  PGDWN: t('keys.pageDown'),
  HOME: t('keys.home'),
  END: t('keys.end'),
  INS: t('keys.insert'),
  DEL: t('keys.delete'),
  BS: t('keys.backspace'),
  Ctrl: t('keys.ctrl'),
  Shift: t('keys.shift'),
}
export function keyCaps(name: string): string[] {
  if (!name) return []
  // La propia tecla puede ser «+»
  const parts = name.endsWith('+')
    ? [...name.slice(0, -1).split('+').filter(Boolean), '+']
    : name.split('+')
  const last = parts.pop()!
  const upper = last.length === 1 && last !== last.toLowerCase()
  return [...parts, ...(upper ? ['Shift'] : []), last].map(
    (p) => caps[p] ?? (p.length === 1 ? p.toUpperCase() : p),
  )
}
