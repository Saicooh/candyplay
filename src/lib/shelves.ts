import type { Media, Series, Status } from './types.ts'
import type { Anime } from './artwork.ts'
import { seasonIds } from './activity.ts'
import { missingEpisodes } from './collection.ts'
import type { LinkedCard } from './continuations.ts'
import { nameOf } from '../discovery/anime.ts'
import { seasonName, episodeName } from './format.ts'

export function seriesKey(m: Media) {
  return m.seriesId ? 'id:' + m.seriesId : 'title:' + m.title.toLowerCase()
}
export type Collection = {
  id: string
  name: string
  smart: boolean
  selected: string[]
  status: Status | ''
  genre: string
  limit: number | null
}
export function members(
  list: Collection,
  series: Series[],
  meta: (m: Media) => Anime | null | undefined,
) {
  const selected = new Set(list.selected)
  return series.filter((s) => {
    if (!list.smart) return selected.has(seriesKey(s.current))
    if (list.status && list.status !== s.status) return false
    const episodes = s.items.filter((m) => m.season)
    if (list.limit && (episodes.length || s.items.length) > list.limit) return false
    return !list.genre || s.items.some((m) => meta(m)?.genres.includes(list.genre))
  })
}
export function readLocal<T>(key: string, fallback: T, valid: (data: T) => boolean): T {
  try {
    const value = JSON.parse(localStorage.getItem(key) ?? 'null')
    if (value && valid(value)) return value
  } catch {
    /* An unreadable entry should not block the library. */
  }
  return fallback
}

export type Part = {
  key: string
  title: string
  format: string
  items: Media[]
  date: number
  anime?: number
  total?: number
  gaps?: number
  firstGap?: number
}
export function localParts(series: Series[], meta: (m: Media) => Anime | null | undefined) {
  const parts = new Map<string, Part>()
  const keyOf = (m: Media) => seriesKey(m) + '/' + (m.season || 'e' + (m.episodeId ?? m.id))
  for (const s of series)
    for (const m of s.items) {
      if (!m.season && /^(NC)?(OP|ED|PV|CM|TRAILER)$/i.test(m.kind ?? '')) continue
      const key = keyOf(m)
      let part = parts.get(key)
      if (!part) {
        const art = m.season ? meta(m) : undefined
        part = {
          key,
          title:
            art?.format === 'MOVIE'
              ? s.title
              : s.title + ' · ' + (m.season ? seasonName(m.season) : episodeName(m)),
          items: [],
          format: art?.format ?? '',
          date: art?.year ? art.year * 10000 : 0,
          anime: seasonIds(art).anilist ?? undefined,
          total: art?.episodes ?? undefined,
        }
        parts.set(key, part)
      }
      part.items.push(m)
    }
  // Use the library's numbering rules, including seasons that continue at episode 13.
  for (const gap of missingEpisodes(
    series,
    () => false,
    () => 0,
    true,
  )) {
    if (gap.reason !== 'gap') continue
    const part = parts.get(keyOf(gap.item))
    if (part) {
      part.gaps = (part.gaps ?? 0) + gap.to - gap.from + 1
      part.firstGap ??= gap.from
    }
  }
  return [...parts.values()]
}
export function partProgress(p: Part, expected: number, unavailable: (item: Media) => boolean) {
  const items = p.items
  const total = Math.max(items.length + (p.gaps ?? 0), expected)
  const done = items.filter((m) => m.watched).length
  const lost = items.filter(unavailable)
  const missing = total - items.length + lost.length
  const last = items.at(-1)
  const gap = p.firstGap ?? (last && total > items.length ? last.episode + 1 : undefined)
  const current = items.find((m) => !m.watched && !m.omitted) ?? items[0]
  const finished = !!current && items.every((m) => m.watched || m.omitted) && total === items.length
  const blocked =
    !finished && !!gap && !!current && (current.watched || (current.episode > gap && !current.played))
  return {
    p,
    current,
    done,
    total,
    missing,
    finished,
    single: missing === 1 && current?.season ? (lost[0]?.episode ?? gap) : undefined,
    playable: !!current && !blocked && !unavailable(current),
  }
}
export function relatedParts(cards: LinkedCard[]) {
  const parts = new Map<number, Part>()
  for (const c of cards) {
    const related = (c.relations?.edges ?? []).flatMap((e) =>
      e?.node?.type === 'ANIME' &&
      ['SEQUEL', 'PREQUEL', 'SIDE_STORY', 'PARENT', 'SPIN_OFF', 'SUMMARY'].includes(e.relationType)
        ? [e.node]
        : [],
    )
    for (const a of [c, ...related]) {
      if (typeof a.id !== 'number' || a.isAdult) continue
      const { year, month, day } = a.startDate
      parts.set(a.id, {
        key: 'anime:' + a.id,
        title: nameOf(a),
        date: year ? year * 10000 + (month ?? 0) * 100 + (day ?? 0) : 0,
        anime: a.id,
        format: a.format ?? '',
        items: [],
        total: a.episodes ?? undefined,
      })
    }
  }
  return [...parts.values()]
}
export type Route = {
  added: string[]
  order: string[]
  remote: Part[]
  omitted: string[]
  chronology: string[]
  mode: 'air' | 'custom' | 'story'
}
export function routeParts(local: Part[], origin: string, route: Route) {
  const byId = new Map(route.remote.map((p) => [p.anime, p]))
  const parts = local
    .filter(
      (p) =>
        p.key.startsWith(origin + '/') ||
        route.added.includes(p.key) ||
        !!(p.anime && byId.has(p.anime)),
    )
    .map((p) => {
      const match = p.anime ? byId.get(p.anime) : undefined
      return match
        ? {
            ...p,
            date: match.date || p.date,
            format: match.format || p.format,
            total: match.total || p.total,
          }
        : p
    })
  const known = new Set(parts.map((p) => p.anime))
  for (const p of route.remote) if (!known.has(p.anime)) parts.push(p)
  const order = route.mode === 'story' ? route.chronology : route.mode === 'custom' ? route.order : []
  const rank = new Map(order.map((k, i) => [k, i]))
  // Keep manually placed entries in position when a missing title becomes available.
  for (const p of parts) {
    const remote = p.anime && byId.get(p.anime)
    if (remote && !rank.has(p.key) && rank.has(remote.key)) rank.set(p.key, rank.get(remote.key)!)
  }
  return parts
    .filter((p) => !route.omitted.includes(p.key))
    .sort(
      (a, b) =>
        (rank.get(a.key) ?? Infinity) - (rank.get(b.key) ?? Infinity) ||
        (a.date || Infinity) - (b.date || Infinity),
    )
}

export type Day = [day: string, id: number, seconds: number]
export function yearStats(rows: Day[], year: number, find: (id: number) => Media | undefined) {
  const days = new Map<string, number>(),
    titles = new Map<string, number>(),
    episodes = new Set<number>()
  let seconds = 0
  for (const [day, id, n] of rows) {
    if (!day.startsWith(year + '-') || n <= 0) continue
    const media = find(id)
    if (!media) continue
    days.set(day, (days.get(day) ?? 0) + n)
    titles.set(media.title, (titles.get(media.title) ?? 0) + n)
    episodes.add(media.episodeId ?? media.id)
    seconds += n
  }
  const cells = []
  const start = Date.UTC(year, 0, 1)
  const offset = (new Date(start).getUTCDay() + 6) % 7
  for (let d = start; d < Date.UTC(year + 1, 0, 1); d += 86400000) {
    const date = new Date(d),
      key = date.toISOString().slice(0, 10)
    cells.push({ date, key, n: days.get(key) ?? 0, week: Math.floor((cells.length + offset) / 7) })
  }
  return {
    seconds,
    episodes: episodes.size,
    days: days.size,
    cells,
    offset,
    top: [...titles].sort((a, b) => b[1] - a[1])[0]?.[0],
  }
}
