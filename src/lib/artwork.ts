import type { Media } from './types.ts'
export type Selection = { source: 'anilist' | 'tv' | 'movie' | 'local'; id: number }
export type Anime = {
  selection: Selection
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
  banner: string
  logo: string
  tmdb: boolean
  details: Record<string, { title?: string; text?: string }>
}
export const identity = (m: Pick<Media, 'title' | 'season'>) => m.title.toLowerCase() + '\0' + m.season
export const hueOf = (title: string) =>
  Array.from(title).reduce((h, c) => (h * 31 + c.codePointAt(0)!) % 360, 217)
export function safeTotal(manual: number, remote: number | undefined | null, episodes: Media[]) {
  if (manual) return manual
  return remote && episodes.every((m) => m.episode <= remote) ? remote : 0
}
export function shortFacts(a: Anime) {
  return [
    a.year,
    a.format === 'MOVIE' ? 'Película' : a.format === 'TV_SHORT' ? 'Serie corta' : a.format,
    a.episodes ? a.episodes + ' ep.' : '',
  ]
    .filter(Boolean)
    .join('  ·  ')
}
export function frameAllowed(m: Media, mode: string, spoilers: boolean, revealed: boolean) {
  return (
    m.id > 0 && !m.missing && mode !== 'never' && (!spoilers || m.watched || m.position > 0 || revealed)
  )
}
