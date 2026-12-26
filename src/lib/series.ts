import { basename, dirname } from './format.ts'
import { t } from './i18n.ts'
import { indexTitles, key } from './titles.ts'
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
  // Basta buscar el mínimo, incluso cuando la lista viene desordenada.
  let media: Media | undefined
  let skipped: Media | undefined
  for (const e of episodes) {
    if (Boolean(e.season) !== Boolean(m.season)) continue
    if (e.season === m.season) {
      if (e.episode <= m.episode) continue
      if (!skipped || e.episode < skipped.episode) skipped = e
    } else if (e.season < m.season) continue
    if ((!media || order(e, media) < 0) && usable(e)) media = e
  }
  if (!media) return
  if (!m.season) return { media }
  const absent = (from: number, to: number) =>
    from > to
      ? undefined
      : from === to
        ? t('gap.episode', { n: from })
        : t(to === from + 1 ? 'gap.pair' : 'gap.range', { from, to })
  let gap: string | undefined
  if (media.season === m.season) gap = absent(m.episode + 1, media.episode - 1)
  else if (skipped) gap = t('gap.episode', { n: skipped.episode })
  else if (media.season > m.season + 1) gap = t('gap.season', { n: m.season + 1 })
  // La numeración continua (T2 E13 tras T1 E12) no deja huecos.
  else if (media.episode !== m.episode + 1) gap = absent(1, media.episode - 1)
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
    reviewed: files.reduce((max, m) => Math.max(max, m.reviewed), last.reviewed),
    watched: files.some((m) => m.watched),
    variants: files,
  }
}
/** El archivo de otro episodio que acompaña al que se está viendo, si aún no se ha abierto ninguno. */
export function sameEdition(e: Media, m: Media, usable: (m: Media) => boolean) {
  if (e.played || !e.variants) return e
  const home = dirname(m.path)
  return e.variants.find((v) => usable(v) && dirname(v.path) === home) ?? e
}
/** Los episodios de una serie en orden, con una sola fila para cada uno. */
function rowsOf(files: Media[], usable: (m: Media) => boolean) {
  // Las altas consecutivas de una carpeta suelen venir ya en orden y sin versiones.
  if (
    files.every((m, i) => {
      if (!i) return true
      const prev = files[i - 1]
      return prev.season === m.season ? prev.episode < m.episode : rank(prev) < rank(m)
    })
  )
    return files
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
  let previous: string | undefined
  let list: Media[] = []
  for (const m of items) {
    if (m.unsure) continue
    if (m.title !== previous) {
      previous = m.title
      const k = m.title.toLocaleLowerCase()
      list = map.get(k) ?? []
      if (!list.length) map.set(k, list)
    }
    list.push(m)
  }
  return Array.from(map, ([slug, files]): Series => {
    const episodes = rowsOf(files, usable)
    const latest = episodes.reduce((a, b) => (b.played > a.played ? b : a))
    // Los especiales están al final. Solo cuentan como pendientes si no hay capítulos normales.
    let first: Media | undefined
    let current: Media | undefined
    for (const e of episodes) {
      if (!e.season && episodes[0].season) break
      if (e.watched) continue
      first ??= e
      if (latest.watched ? order(e, latest) > 0 : e.position) {
        current = e
        break
      }
    }
    current = !latest.watched && latest.played ? latest : (current ?? first ?? episodes[0])
    return {
      title: current.title,
      items: episodes,
      current,
      played: latest.played,
      status: !first
        ? 'finished'
        : paused.has(slug)
          ? 'paused'
          : episodes.some(started)
            ? 'watching'
            : 'pending',
    }
  }).sort((a, b) => b.played - a.played)
}
/** Separa las carpetas de una pasada, sin mezclar versiones de carpetas diferentes. */
export function byFolder(items: Media[]) {
  const folders = new Map<number, Media[]>()
  for (const m of items) {
    if (m.folder === null || m.unsure) continue
    const list = folders.get(m.folder)
    if (list) list.push(m)
    else folders.set(m.folder, [m])
  }
  return folders
}

/** Las rutas no cambian cuando llega una ficha nueva con otros nombres para la serie. */
export function indexFiles(items: Media[], all: Series[]) {
  // Si coincide una serie, solo se muestra el archivo del episodio en curso.
  const hiddenBy = new Map<number, Series>()
  for (const s of all) {
    for (const m of s.items) if (m.id !== s.current.id) hiddenBy.set(m.id, s)
  }
  const folders = new Map<string, string>()
  const paths = items.map((media) => ({ media, owner: hiddenBy.get(media.id), name: '', folder: '' }))
  let previous = ''
  let candidates = paths
  return (q: string, series: Series[]) => {
    const found = new Set(series)
    // Al ampliar la consulta solo pueden coincidir rutas que ya coincidían.
    // Se conservan incluso las ocultas, pues puede dejar de coincidir su serie.
    const source = q.includes(previous) ? candidates : paths
    const files: Media[] = []
    candidates = source.filter((p) => {
      if (p.owner && found.has(p.owner)) return true
      // No procesar miles de rutas aún ocultas al escribir la primera letra.
      if (!p.name) {
        const dir = dirname(p.media.path)
        if (!folders.has(dir)) folders.set(dir, key(dir))
        p.folder = folders.get(dir)!
        p.name = key(basename(p.media.path))
      }
      if (!p.name.includes(q) && !p.folder.includes(q)) return false
      files.push(p.media)
      return true
    })
    previous = q
    return files
  }
}
export type Results = { series: Series[]; files: Media[] }
export function search(
  titles: ReturnType<typeof indexTitles>,
  paths: ReturnType<typeof indexFiles>,
  query: string,
): Results {
  const q = key(query)
  if (!q) return { series: [], files: [] }
  const series = titles.matching(q)
  return { series, files: paths(q, series) }
}
/** Series por título o alias y archivos por nombre o carpeta. */
export function find(
  all: Series[],
  items: Media[],
  query: string,
  aliases?: (m: Media) => string[],
): Results {
  if (!key(query)) return { series: [], files: [] }
  return search(indexTitles(all, aliases), indexFiles(items, all), query)
}
