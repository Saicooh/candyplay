import { decimal, locale, t } from '../lib/i18n.ts'
import { nextEpisode, type TotalOf } from '../lib/series.ts'
import type { Media, Series } from '../lib/types.ts'

export type Airing = { episode: number; airingAt: number }
export type Card = {
  // Numeric IDs in older saved cards belong to AniList.
  id: number | `mal:${number}`
  idMal: number | null
  mal?: { rank: number; genres: string[]; description: string | null }
  title: { romaji: string; english: string | null; native: string | null }
  isAdult: boolean
  coverImage: { extraLarge: string | null }
  averageScore: number | null
  format: string | null
  episodes: number | null
  status: string | null
  startDate: { year: number | null; month: number | null; day: number | null }
  nextAiringEpisode: Airing | null
}
export type Related = Card & { type: string }
export type Detail = Card & {
  relations?: { edges: ({ relationType: string; node: Related | null } | null)[] }
  recommendations?: { nodes: ({ mediaRecommendation: Related | null } | null)[] }
  description: string | null
  bannerImage: string | null
  genres: string[]
  trailer: { site: string; id: string } | null
  characters: { nodes: { name: { full: string }; image: { medium: string } }[] }
}
export type Show = Airing & { media: Card }
type Page = { pageInfo: { hasNextPage: boolean } }
export type Day = Page & { airingSchedules: Show[] }
export type Catalog = Page & { media: Card[] }
export const rows = ['current', 'trending', 'upcoming'] as const
export type Row = (typeof rows)[number]
export type Home = Record<Row, { media: Card[] }> & { today: Day }
export type Mode = Row | 'ranking' | 'saved' | 'search'
export const seasons = ['WINTER', 'SPRING', 'SUMMER', 'FALL'] as const
export function seasonAt(time: number) {
  const date = new Date(time)
  return { season: seasons[Math.floor(date.getMonth() / 3)], year: date.getFullYear() }
}

// Calendar days are local. Some days in Santiago have 23 or 25 hours.
export function dayAt(time: number, offset = 0) {
  const d = new Date(time)
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() + offset).getTime()
}
export function windowFor(time: number) {
  return { from: dayAt(time) / 1000 - 1, to: dayAt(time, 1) / 1000 }
}
export function dateKey(time: number) {
  const d = new Date(time)
  return d.getFullYear() * 10000 + (d.getMonth() + 1) * 100 + d.getDate()
}
export function countdown(at: number, now: number) {
  const minutes = Math.ceil((at * 1000 - now) / 60000)
  if (minutes <= 0) return t('discovery.aired')
  if (minutes >= 1440) return t('discovery.days', { n: Math.floor(minutes / 1440) })
  const hours = Math.floor(minutes / 60)
  const time = [hours ? hours + ' h' : '', minutes % 60 ? (minutes % 60) + ' min' : '']
    .filter(Boolean)
    .join(' ')
  return t('discovery.in', { time })
}
export function premiere({ startDate: { year, month, day } }: Card, now: number) {
  if (!year) return t('discovery.noDate')
  if (!month) return String(year)
  const date = new Date(year, month - 1, day ?? 1)
  const text = date.toLocaleDateString(locale, {
    year: 'numeric',
    month: 'short',
    day: day ? 'numeric' : undefined,
  })
  const n = Math.round((date.getTime() - dayAt(now)) / 86400000)
  if (!day || n < 0) return text
  const when = n ? t('discovery.days', { n }) : t('format.today')
  return `${text} (${when})`
}
export function nameOf(a: Card) {
  return a.title.romaji || a.title.english || a.title.native || 'AniList'
}

export function scoreOf(a: Card) {
  return a.averageScore ? decimal(a.averageScore / 10, a.mal ? 2 : 1) : ''
}

export function malKey(id: number): Card['id'] {
  return `mal:${id}`
}

export function savedKey(card: Card) {
  return card.idMal ? malKey(card.idMal) : card.id
}

export function suggestion(s: Series, unavailable: (m: Media) => boolean, totalOf?: TotalOf) {
  const m = s.current
  if (m.watched || m.duration < 60 || m.position <= 0 || m.duration - m.position > 30 || unavailable(m))
    return
  const next = nextEpisode(s.items, m, (e) => !unavailable(e), totalOf)
  if (next && !next.gap && !next.media.watched && !next.media.omitted) return next.media
}

type LinkedId = (m: Media) => number | null | undefined
export function localIndex(series: Series[], linked: LinkedId, mal?: LinkedId) {
  const index = new Map<Card['id'], { series: Series; episode: Media; finished: boolean }>()
  for (const s of series) {
    const seasons = new Map<number, Media[]>()
    for (const m of s.items) {
      const items = seasons.get(m.season)
      if (items) items.push(m)
      else seasons.set(m.season, [m])
    }
    for (const items of seasons.values()) {
      const m = items[0]
      const id = linked(m)
      if (!id || index.has(id)) continue
      const first = items.find((e) => !e.watched && !e.omitted)
      const entry = {
        series: s,
        episode: s.current.season === m.season ? s.current : (first ?? m),
        finished: !first,
      }
      index.set(id, entry)
      const idMal = mal?.(m)
      if (idMal && !index.has(malKey(idMal))) index.set(malKey(idMal), entry)
    }
  }
  return index
}

export function homeRows(
  data: Home,
  excluded: Set<Card['id']>,
  now: number,
  visible: (a: Card) => boolean,
) {
  const seen = new Set(excluded)
  function take(a: Card) {
    if (!visible(a) || seen.has(a.id)) return false
    seen.add(a.id)
    return true
  }
  // Upcoming broadcasts first, then the most recently aired episodes.
  const distance = (x: Show) =>
    Math.abs(x.airingAt * 1000 - now) + (x.airingAt * 1000 <= now ? 86400000 : 0)
  const today = [...data.today.airingSchedules]
    .sort((a, b) => distance(a) - distance(b))
    .filter((s) => take(s.media))
  const current = data.current.media.filter(take)
  const trending = data.trending.media.filter((a) => a.status !== 'NOT_YET_RELEASED').filter(take)
  const upcoming = data.upcoming.media.filter(take)
  return { today, current, trending, upcoming }
}
