import type { Media, Series } from './types.ts'

export function clock(s: number) {
  const pad = (v: number) => String(Math.floor(v)).padStart(2, '0')
  return (s >= 3600 ? Math.floor(s / 3600) + ':' : '') + pad((s / 60) % 60) + ':' + pad(s % 60)
}
export function progress(m: Media) {
  return m.duration ? Math.max(0, Math.min(100, (m.position / m.duration) * 100)) : 0
}
export function tag(m: Media) {
  return m.season ? 'T' + m.season + ' E' + m.episode : 'Especial ' + m.episode
}
export const seasonName = (n: number) => (n ? 'Temporada ' + n : 'Especiales')
export const episodeName = (m: Media) => (m.season ? 'Episodio ' : 'Especial ') + m.episode
export const place = (m: Media) =>
  m.season ? seasonName(m.season) + ' · ' + episodeName(m) : episodeName(m)
export const basename = (path: string) => path.split(/[/\\]/).pop() || path
export const dirname = (path: string) =>
  path.slice(0, Math.max(0, path.length - basename(path).length - 1))
export const plural = (n: number, one: string, many = one + 's') => n + ' ' + (n === 1 ? one : many)
/** Última vez que se abrió, aunque fuera para repasar un episodio ya visto. */
export const seen = (m: Media) => Math.max(m.played, m.reviewed)
const midnight = (time: number) => new Date(time).setHours(0, 0, 0, 0)
export function dayName(time: number, now = Date.now()) {
  const days = Math.round((midnight(now) - midnight(time)) / 86400000)
  if (days === 0) return 'Hoy'
  if (days === 1) return 'Ayer'
  const date = new Date(time)
  const text =
    days > 1 && days < 7
      ? date.toLocaleDateString('es-CL', { weekday: 'long' })
      : date.toLocaleDateString('es-CL', {
          day: 'numeric',
          month: 'long',
          ...(date.getFullYear() === new Date(now).getFullYear() ? {} : { year: 'numeric' }),
        })
  return text[0].toUpperCase() + text.slice(1)
}
export const hour = (time: number) =>
  new Date(time).toLocaleTimeString('es-CL', { hour: '2-digit', minute: '2-digit', hour12: false })
/** Punto en el que quedó, como «08:14 de 23:40». */
export const reached = (m: Media) => clock(m.position) + ' de ' + clock(m.duration)
export const remaining = (m: Media) =>
  Math.max(1, Math.round((m.duration - m.position) / 60)) + ' min restantes'
export function description(s: Series) {
  const m = s.current
  if (s.status === 'Terminadas') return 'Terminada'
  if (s.status === 'Pausadas') return tag(m) + '  ·  En pausa'
  return (
    tag(m) +
    (m.position > 0 && m.duration > m.position
      ? '  ·  ' + remaining(m)
      : s.played
        ? '  ·  Siguiente episodio'
        : '  ·  Pendiente')
  )
}
