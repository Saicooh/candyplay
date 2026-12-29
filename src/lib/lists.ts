import { malKey, type Card } from '../discovery/anime.ts'
import type { WatchState } from './activity.ts'
import type { Series, Media } from './types.ts'

export type Provider = 'mal' | 'anilist'
export type Entry = {
  id: number
  malId: number | null
  title: string
  english: string | null
  native: string | null
  year: number | null
  cover: string | null
  thumbnail: string | null
  genres?: string[]
  format: string | null
  minutes: number | null
  total: number | null
  status: WatchState
  progress: number
  score: number
  updated: string
}
export type Page = { items: Entry[]; more: boolean; format: string }
export type Membership = { provider: Provider; entry: Entry; scale: string }
export type Row = { card: Card; accounts: Membership[] }
export type Source = { provider: Provider; entries: Entry[]; scale: string }

export function maximum(scale: string) {
  return ({ POINT_100: 100, POINT_5: 5, POINT_3: 3 } as Record<string, number>)[scale] ?? 10
}

export function toCard(entry: Entry, provider: Provider, alternate?: Entry): Card {
  // AniList sometimes returns the same small file for both sizes.
  const full = entry.cover !== entry.thumbnail ? entry.cover : null
  return {
    id: provider === 'mal' ? malKey(entry.id) : entry.id,
    idMal: entry.malId,
    isAdult: false,
    title: { romaji: entry.title, english: entry.english, native: entry.native },
    coverImage: {
      extraLarge: full ?? alternate?.cover ?? entry.thumbnail ?? alternate?.thumbnail ?? null,
    },
    startDate: { year: entry.year, month: null, day: null },
    format: entry.format,
    episodes: entry.total,
    status: null,
    nextAiringEpisode: null,
    averageScore: null,
  }
}

export function listPosters({ card, accounts }: Row, listing: boolean) {
  const main = card.coverImage.extraLarge
  const entries = accounts.map((a) => a.entry)
  const thumbnails = entries.map((e) => e.thumbnail)
  const urls = [main, ...entries.map((e) => e.cover), ...thumbnails]
  if (listing) {
    const small = entries.find((e) => e.cover === main)?.thumbnail ?? thumbnails.find(Boolean)
    if (small) urls.unshift(small)
  }
  return [...new Set(urls.filter((url) => !!url))]
}

// Never join titles, or plain numeric IDs from separate services.
export function combine(sources: Source[]): Row[] {
  const rows: Row[] = []
  const mal = new Map<number, Row>()
  for (const provider of ['mal', 'anilist'] as const) {
    const source = sources.find((s) => s.provider === provider)
    if (!source) continue
    for (const entry of source.entries) {
      const account = { provider, entry, scale: source.scale }
      const other = provider === 'anilist' && entry.malId ? mal.get(entry.malId) : undefined
      const card = toCard(entry, provider, other?.accounts[0].entry)
      if (other) {
        other.accounts.push(account)
        other.card = card
        mal.delete(entry.malId!)
      } else {
        const row = { card, accounts: [account] }
        if (provider === 'mal') mal.set(entry.id, row)
        rows.push(row)
      }
    }
  }
  return rows
}

export function updated({ provider, entry }: Membership) {
  return provider === 'mal' ? Date.parse(entry.updated) || 0 : Number(entry.updated) * 1000
}

export function episodeAt(local: { series: Series; episode: Media } | undefined, number: number) {
  return local?.series.items.find((m) => m.season === local.episode.season && m.episode === number)
}

export function candidates(
  series: Series[],
  unavailable: (m: Media) => boolean,
  mode: 'pending' | 'watching' | 'all',
) {
  return series
    .filter((s) => {
      const m = s.current
      return (
        (mode === 'all' || s.status === mode) &&
        s.status !== 'paused' &&
        s.status !== 'finished' &&
        !m.unsure &&
        m.season > 0 &&
        !unavailable(m) &&
        !m.watched &&
        (s.status !== 'pending' || m.episode === 1)
      )
    })
    .map((s) => s.current)
}

// An equally likely sample of the whole library, with no duplicate slices.
export function draw(pool: Media[], random = Math.random) {
  const picks = [...pool]
  for (let i = 0; i < Math.min(8, picks.length); i++) {
    const j = i + Math.floor(random() * (picks.length - i))
    const swap = picks[i]
    picks[i] = picks[j]
    picks[j] = swap
  }
  return picks.slice(0, 8)
}
