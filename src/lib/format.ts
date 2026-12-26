import { locale, t } from './i18n.ts'
import type { Media, Series } from './types.ts'

export function clock(s: number) {
  const pad = (v: number) => String(Math.floor(v)).padStart(2, '0')
  return (s >= 3600 ? Math.floor(s / 3600) + ':' : '') + pad((s / 60) % 60) + ':' + pad(s % 60)
}
export function progress(m: Media) {
  return m.duration ? Math.max(0, Math.min(100, (m.position / m.duration) * 100)) : 0
}
type Numbered = Pick<Media, 'season' | 'episode'>
export function tag(m: Numbered) {
  return m.season ? t('format.tag', { season: m.season, episode: m.episode }) : episodeName(m)
}
export const seasonName = (n: number) => (n ? t('format.season', { n }) : t('format.specials'))
export const episodeName = (m: Numbered) =>
  t(m.season ? 'format.episode' : 'format.special', { n: m.episode })
export const place = (m: Numbered) =>
  m.season ? seasonName(m.season) + ' · ' + episodeName(m) : episodeName(m)
const separator = (path: string) => Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\'))
export const basename = (path: string) => path.slice(separator(path) + 1) || path
export function dirname(path: string) {
  const at = separator(path)
  return at < 0 || at === path.length - 1 ? '' : path.slice(0, at)
}
/** Última vez que se abrió, aunque fuera para repasar un episodio ya visto. */
export const seen = (m: Media) => Math.max(m.played, m.reviewed)
const midnight = (time: number) => new Date(time).setHours(0, 0, 0, 0)
function dateFormats(language: string) {
  const format = (options: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat(language, options)
  return {
    language,
    weekday: format({ weekday: 'long' }),
    day: format({ day: 'numeric', month: 'long' }),
    year: format({ day: 'numeric', month: 'long', year: 'numeric' }),
    time: format({
      minute: '2-digit',
      // En español siempre son 24 horas, aunque el sistema proponga 12.
      ...(language.startsWith('es') ? { hour: '2-digit', hour12: false } : { hour: 'numeric' }),
    }),
  }
}
let dates: ReturnType<typeof dateFormats>
function formats() {
  if (dates?.language !== locale) dates = dateFormats(locale)
  return dates
}
/** El día tal como se escribe dentro de una frase. */
export function dayInSentence(time: number, now = Date.now()) {
  const days = Math.round((midnight(now) - midnight(time)) / 86400000)
  if (days === 0) return t('format.today').toLowerCase()
  if (days === 1) return t('format.yesterday').toLowerCase()
  const date = new Date(time)
  if (Number.isNaN(date.getTime())) return date.toString()
  const kind =
    days > 1 && days < 7
      ? 'weekday'
      : date.getFullYear() === new Date(now).getFullYear()
        ? 'day'
        : 'year'
  return formats()[kind].format(date)
}
export function dayName(time: number, now = Date.now()) {
  const text = dayInSentence(time, now)
  return text[0].toUpperCase() + text.slice(1)
}
export function hour(time: number) {
  const date = new Date(time)
  return Number.isNaN(date.getTime()) ? date.toString() : formats().time.format(date)
}
/** Punto en el que quedó, como «08:14 de 23:40». */
export const reached = (m: Media) =>
  t('format.reached', { at: clock(m.position), total: clock(m.duration) })
export const remaining = (m: Media) =>
  t('format.remaining', { n: Math.max(1, Math.round((m.duration - m.position) / 60)) })
export function description(s: Series) {
  const m = s.current
  if (s.status === 'finished') return t('status.finished')
  if (s.status === 'paused') return tag(m) + '  ·  ' + t('status.paused')
  return (
    tag(m) +
    '  ·  ' +
    (m.position > 0 && m.duration > m.position
      ? remaining(m)
      : t(s.played ? 'library.nextEpisode' : 'status.pending'))
  )
}
