import { basename, dirname } from './format.ts'
import { key, matches } from './titles.ts'
import type { Media, Series, SeriesNote } from './types.ts'

// Los especiales quedan al final de la lista y nunca siguen a un episodio normal.
const rank = (m: Media) => (m.season ? m.season : Infinity)
const order = (a: Media, b: Media) =>
  (a.season === b.season ? 0 : rank(a) - rank(b)) || a.episode - b.episode || a.id - b.id
export type Next = { media: Media; gap?: string }
/** El siguiente episodio que se puede abrir y, si antes falta alguno, cuál. */
export function nextEpisode(
  episodes: Media[],
  m: Media,
  usable: (e: Media) => boolean = () => true,
): Next | undefined {
  const rest = episodes
    .filter((e) => !e.season === !m.season)
    .filter((e) => (e.season === m.season ? e.episode > m.episode : e.season > m.season))
    .sort(order)
  const media = rest.find(usable)
  if (!media) return
  if (!m.season) return { media }
  const absent = (from: number, to: number) =>
    from > to
      ? undefined
      : from === to
        ? 'Falta el episodio ' + from
        : 'Faltan los episodios ' + from + (to === from + 1 ? ' y ' : ' a ') + to
  let gap: string | undefined
  if (media.season === m.season) gap = absent(m.episode + 1, media.episode - 1)
  else {
    const skipped = rest.find((e) => e.season === m.season)
    if (skipped) gap = 'Falta el episodio ' + skipped.episode
    else if (media.season > m.season + 1) gap = 'Falta la temporada ' + (m.season + 1)
    // La numeración continua (T2 E13 tras T1 E12) no deja huecos.
    else if (media.episode !== m.episode + 1) gap = absent(1, media.episode - 1)
  }
  return gap ? { media, gap } : { media }
}
export const started = (m: Media) => m.watched || m.played > 0 || m.position > 0
const usableFile = (m: Media) => !m.missing
/**
 * Une las versiones de un mismo episodio. Se abre la última que se vio o la de la carpeta que se
 * venía viendo, y siempre desde el punto al que se llegó con cualquiera de ellas.
 */
function merge(files: Media[], usable: (m: Media) => boolean, home: string): Media {
  const last = files.reduce((a, b) => (b.played > a.played ? b : a))
  const shown =
    last.played && usable(last)
      ? last
      : (files.find((m) => usable(m) && dirname(m.path) === home) ?? files.find(usable) ?? last)
  return {
    ...shown,
    position: last.position,
    duration: shown.duration || last.duration,
    played: last.played,
    reviewed: Math.max(...files.map((m) => m.reviewed)),
    watched: files.some((m) => m.watched),
    variants: files,
  }
}
/** El archivo de otro episodio que acompaña al que se está viendo, si aún no se ha abierto ninguno. */
export function sameEdition(e: Media, m: Media, usable: (m: Media) => boolean) {
  if (e.played) return e
  return e.variants?.find((v) => usable(v) && dirname(v.path) === dirname(m.path)) ?? e
}
/** Los episodios de una serie en orden, con una sola fila para cada uno. */
function rowsOf(files: Media[], usable: (m: Media) => boolean) {
  files.sort(order)
  const latest = files.reduce((a, b) => (b.played > a.played ? b : a))
  const home = latest.played ? dirname(latest.path) : ''
  const rows: Media[] = []
  for (let i = 0; i < files.length;) {
    const { season, episode } = files[i]
    let end = i + 1
    while (end < files.length && files[end].season === season && files[end].episode === episode) end++
    rows.push(end - i === 1 ? files[i] : merge(files.slice(i, end), usable, home))
    i = end
  }
  return rows
}
export function group(items: Media[], notes: SeriesNote[] = [], usable = usableFile): Series[] {
  const paused = new Set(notes.filter((n) => n.paused).map((n) => n.title.toLocaleLowerCase()))
  const map = new Map<string, Media[]>()
  for (const m of items) {
    if (m.unsure) continue
    const k = m.title.toLocaleLowerCase()
    if (!map.has(k)) map.set(k, [])
    map.get(k)!.push(m)
  }
  return Array.from(map, ([slug, files]): Series => {
    const episodes = rowsOf(files, usable)
    const latest = episodes.reduce((a, b) => (b.played > a.played ? b : a))
    // Un especial sin ver no impide que la serie conste como terminada.
    const main = episodes.some((e) => e.season) ? episodes.filter((e) => e.season) : episodes
    const pending = main.filter((e) => !e.watched)
    const current = latest.watched
      ? (nextEpisode(pending, latest)?.media ?? pending[0] ?? episodes[0])
      : latest.played
        ? latest
        : (pending.find((e) => e.position) ?? pending[0] ?? episodes[0])
    return {
      title: current.title,
      items: episodes,
      current,
      played: latest.played,
      status: !pending.length
        ? 'Terminadas'
        : paused.has(slug)
          ? 'Pausadas'
          : episodes.some(started)
            ? 'En curso'
            : 'Pendientes',
    }
  }).sort((a, b) => b.played - a.played)
}
export type Results = { series: Series[]; files: Media[] }
/** Series por título o alias y archivos por nombre o carpeta. */
export function find(
  all: Series[],
  items: Media[],
  query: string,
  aliases?: (m: Media) => string[],
): Results {
  const q = key(query)
  if (!q) return { series: [], files: [] }
  const series = all.filter((s) =>
    matches(s.title, q, s.current.sample?.aliases ?? aliases?.(s.current)),
  )
  const known = new Map(series.flatMap((s) => s.items.map((m) => [m.id, s.current.id] as const)))
  const files = items.filter((m) => {
    // De una serie que ya aparece solo interesa el archivo del episodio en curso.
    if (known.has(m.id) && known.get(m.id) !== m.id) return false
    return key(basename(m.path)).includes(q) || key(dirname(m.path)).includes(q)
  })
  return { series, files }
}
