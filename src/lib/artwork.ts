import { t } from './i18n.ts'
import type { Media } from './types.ts'

export type Selection = { source: 'anilist' | 'tv' | 'movie' | 'local'; id: number }
export type Anime = {
  selection: Selection
  linkedId?: number | null
  malId?: number | null
  title: string
  native: string
  aliases: string[]
  format: string
  year: number | null
  episodes: number | null
  score: number | null
  genres: string[]
  synopsis: string
  color: string
  poster: string
  posterUrl?: string
  banner: string
  logo: string
  tmdb: boolean
  details: Record<string, { title?: string; text?: string }>
}
export const identity = (m: Pick<Media, 'title' | 'season'>) => m.title.toLowerCase() + '\0' + m.season
export const hueOf = (title: string) =>
  Array.from(title).reduce((h, c) => (h * 31 + c.codePointAt(0)!) % 360, 217)
export const tintOf = (title: string, color?: string) =>
  color?.match(/^#[a-f0-9]{6}$/i) ? color : 'hsl(' + hueOf(title) + ' 52% 56%)'
export function safeTotal(manual: number, remote: number | undefined | null, episodes: Media[]) {
  if (manual) return manual
  return remote && episodes.every((m) => m.episode <= remote) ? remote : 0
}
export function formatLabel(format: string | null) {
  if (format === 'MOVIE') return t('artwork.movie')
  if (format === 'TV_SHORT') return t('artwork.short')
  if (format === 'SPECIAL') return t('artwork.special')
  if (format === 'TV_SPECIAL') return t('artwork.tvSpecial')
  return format ?? ''
}
export function shortFacts(a: Anime) {
  return [
    a.year,
    formatLabel(a.format),
    a.episodes ? t('artwork.episodes', { n: a.episodes }) : '',
  ].filter(Boolean)
}
/** Older cache entries store genre names in Spanish. */
const genres = {
  action: ['Action', 'Acción'],
  actionAdventure: ['Action & Adventure'],
  adventure: ['Adventure', 'Aventura'],
  animation: ['Animation', 'Animación'],
  comedy: ['Comedy', 'Comedia'],
  crime: ['Crime', 'Crimen'],
  documentary: ['Documentary', 'Documental'],
  drama: ['Drama'],
  ecchi: ['Ecchi'],
  family: ['Family', 'Familia'],
  fantasy: ['Fantasy', 'Fantasía'],
  history: ['History', 'Historia'],
  horror: ['Horror', 'Terror'],
  kids: ['Kids'],
  mahouShoujo: ['Mahou Shoujo'],
  mecha: ['Mecha'],
  music: ['Music', 'Música'],
  mystery: ['Mystery', 'Misterio'],
  psychological: ['Psychological', 'Psicológico'],
  romance: ['Romance'],
  sciFi: ['Sci-Fi', 'Science Fiction', 'Ciencia ficción'],
  sciFiFantasy: ['Sci-Fi & Fantasy'],
  sliceOfLife: ['Slice of Life', 'Vida cotidiana'],
  sports: ['Sports', 'Deportes'],
  supernatural: ['Supernatural', 'Sobrenatural'],
  thriller: ['Thriller', 'Suspenso', 'Suspense'],
  war: ['War', 'Bélica'],
  warPolitics: ['War & Politics'],
}

export const isGenre = (name: string) => Object.values(genres).some((names) => names.includes(name))

export function genre(name: string) {
  const ids = Object.keys(genres) as (keyof typeof genres)[]
  const id = ids.find((k) => genres[k].includes(name))
  return id ? t(`genres.${id}`) : name
}
export function frameAllowed(m: Media, mode: string, spoilers: boolean, revealed: boolean) {
  return (
    m.id > 0 && !m.missing && mode !== 'never' && (!spoilers || m.watched || m.position > 0 || revealed)
  )
}
