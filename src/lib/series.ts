import { basename, dirname } from './format.ts'
import { t } from './i18n.ts'
import { indexTitles, key } from './titles.ts'
import type { Media, Series, SeriesNote } from './types.ts'

// Season zero denotes specials, which sort after regular episodes.
const rank = (m: Media) => (m.season ? m.season : Infinity)
export const sameEpisode = (a: Media, b: Media) =>
  a.episodeId != null || b.episodeId != null
    ? a.episodeId === b.episodeId
    : a.unsure || b.unsure
      ? a.id === b.id
      : a.season === b.season &&
        a.episode === b.episode &&
        a.kind === b.kind &&
        a.title?.toLowerCase() === b.title?.toLowerCase()

const order = (a: Media, b: Media) =>
  (a.season === b.season ? 0 : rank(a) - rank(b)) ||
  a.episode - b.episode ||
  (a.kind ?? '').localeCompare(b.kind ?? '') ||
  (a.episodeId ?? 0) - (b.episodeId ?? 0) ||
  a.id - b.id
export type Next = { media: Media; gap?: string }
export type TotalOf = (m: Media) => number | null | undefined

const absent = (from: number, to: number) =>
  from > to
    ? undefined
    : from === to
      ? t('gap.episode', { n: from })
      : t(to === from + 1 ? 'gap.pair' : 'gap.range', { from, to })

export function nextEpisode(
  episodes: Media[],
  m: Media,
  usable: (e: Media) => boolean = () => true,
  totalOf?: TotalOf,
): Next | undefined {
  let media: Media | undefined
  let skipped: Media | undefined
  for (const e of episodes) {
    if (Boolean(e.season) !== Boolean(m.season)) continue
    if (e.season === m.season) {
      if (sameEpisode(e, m) || order(e, m) <= 0) continue
      if (!skipped || e.episode < skipped.episode) skipped = e
    } else if (e.season < m.season) continue
    if ((!media || order(e, media) < 0) && usable(e)) media = e
  }
  if (!media) return
  if (!m.season) return { media }
  const total = media.season !== m.season ? (totalOf?.(m) ?? 0) : 0
  let gap: string | undefined
  if (media.season === m.season) gap = absent(m.episode + 1, media.episode - 1)
  else if (skipped) gap = t('gap.episode', { n: skipped.episode })
  else if (total > m.episode) gap = absent(m.episode + 1, total)
  else if (media.season > m.season + 1) gap = t('gap.season', { n: m.season + 1 })
  // Some series continue numbering across seasons, e.g. S1E12 followed by S2E13.
  else if (media.episode !== m.episode + 1) gap = absent(1, media.episode - 1)
  return gap ? { media, gap } : { media }
}
/** Episodes of the season still to be marked, up to and including this one. */
export const unwatched = (episodes: Media[], m: Media) =>
  episodes.filter(
    (e) => e.season === m.season && e.kind === m.kind && e.episode <= m.episode && !e.watched,
  )
export const started = (m: Media) => m.watched || m.played > 0 || m.position > 0
/** Unstarted episodes that come before a started one. Expects the order used by `group`. */
export function passed(episodes: Media[]) {
  const before: Media[] = []
  let reached = false
  for (let i = episodes.length - 1; i >= 0; i--) {
    const m = episodes[i]
    // Progress in the specials says nothing about the regular episodes, and vice versa.
    if (Boolean(m.season) !== Boolean(episodes[i + 1]?.season)) reached = false
    if (started(m)) reached = true
    else if (reached) before.push(m)
  }
  return before
}
const usableFile = (m: Media) => !m.missing
/** Carry the resume position across versions when the last file is unavailable. */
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

export function sameEdition(e: Media, m: Media, usable: (m: Media) => boolean) {
  if (e.played || !e.variants) return e
  const home = dirname(m.path)
  return e.variants.find((v) => usable(v) && dirname(v.path) === home) ?? e
}

function rowsOf(files: Media[], usable: (m: Media) => boolean) {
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
    let end = i + 1
    while (end < files.length && sameEpisode(files[i], files[end])) end++
    rows.push(end - i === 1 ? files[i] : merge(files.slice(i, end), usable, home))
    i = end
  }
  return rows
}
export function group(
  items: Media[],
  notes: SeriesNote[] = [],
  usable = usableFile,
  options: { totalOf?: TotalOf; omit?: (m: Media) => boolean } = {},
): Series[] {
  const paused = new Set(notes.filter((n) => n.paused).map((n) => n.title.toLocaleLowerCase()))
  const map = new Map<string | number, Media[]>()
  let previous: string | number | undefined
  let list: Media[] = []
  for (const m of items) {
    if (m.unsure) continue
    const k = m.seriesId ?? m.title.toLocaleLowerCase()
    if (k !== previous) {
      previous = k
      list = map.get(k) ?? []
      if (!list.length) map.set(k, list)
    }
    list.push(m)
  }
  return Array.from(map, ([, files]): Series => {
    let episodes = rowsOf(files, usable)
    const latest = episodes.reduce((a, b) => (b.played > a.played ? b : a))
    // Skipping is reversible. Never change the raw snapshot or an interrupted episode.
    const omit = options.omit
    if (omit) {
      let previous: Media | undefined
      episodes = episodes.map((e) => {
        // Follow the same contiguous run as autoplay. A future extra after
        // an unplayed main episode has not been skipped yet.
        const skipped =
          e.season &&
          e.season === previous?.season &&
          e.episode === previous.episode + 1 &&
          !started(e) &&
          usable(e) &&
          omit(e)
        previous = e.watched || skipped ? e : undefined
        if (skipped) return { ...e, omitted: true }
        return e
      })
    }
    // Specials count toward completion only in series without regular episodes.
    let first: Media | undefined
    let current: Media | undefined
    for (const e of episodes) {
      if (!e.season && episodes[0].season) break
      if (e.watched || e.omitted) continue
      first ??= e
      if (latest.watched ? order(e, latest) > 0 : e.position) {
        current = e
        break
      }
    }
    current = !latest.watched && latest.played ? latest : (current ?? first ?? episodes[0])
    // Don't feature the sequel as playable when the current season ends with a known hole.
    let gap: string | undefined
    if (latest.watched && latest.season && current.season > latest.season) {
      const last = episodes.filter((m) => m.season === latest.season).at(-1)!
      gap = absent(last.episode + 1, options.totalOf?.(last) ?? 0)
      if (gap) current = latest
    }
    return {
      title: current.title,
      items: episodes,
      current,
      ...(gap && { gap }),
      played: latest.played,
      status: !first
        ? 'finished'
        : paused.has(current.title.toLocaleLowerCase())
          ? 'paused'
          : episodes.some(started)
            ? 'watching'
            : 'pending',
    }
  }).sort((a, b) => b.played - a.played)
}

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

export function indexFiles(items: Media[], all: Series[]) {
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
    // Keep hidden files as candidates. A longer query may stop matching their series.
    const source = q.includes(previous) ? candidates : paths
    const files: Media[] = []
    candidates = source.filter((p) => {
      if (p.owner && found.has(p.owner)) return true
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

export function find(
  all: Series[],
  items: Media[],
  query: string,
  aliases?: (m: Media) => string[],
): Results {
  if (!key(query)) return { series: [], files: [] }
  return search(indexTitles(all, aliases), indexFiles(items, all), query)
}
