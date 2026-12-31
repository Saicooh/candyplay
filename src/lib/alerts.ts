import type { Airing, Card, Day, Detail } from '../discovery/anime.ts'
import { related } from './parts.ts'
import type { Media, Series } from './types.ts'

export function following(
  s: Series,
  unavailable: (m: Media) => boolean,
  totalOf: (m: Media) => number | undefined | null = () => undefined,
) {
  if (s.status === 'paused') return
  const last = s.items.filter((m) => m.season && (m.watched || m.position || m.played)).at(-1)
  if (!last?.watched) return
  const total = totalOf(last)
  let through = last.episode
  for (const m of s.items) {
    if (m.season === last.season && m.episode === through + 1 && m.omitted) through++
  }
  const next = s.items.find((m) => m.season === last.season + 1)
  // Never skip a known gap or use the old season's airing schedule for its sequel.
  const boundary =
    next &&
    (!total || total === through) &&
    !s.items.some((m) => m.season === last.season && m.episode > through)
  const anchor = boundary ? next : last
  const season = anchor.season
  const episode = boundary && next.episode !== through + 1 ? 1 : through + 1
  const local = s.items.find((m) => m.season === season && m.episode === episode)
  if (total && !boundary && !local && through >= total && through > last.episode) return
  if (local?.position || local?.played || (local && unavailable(local))) return
  return { last, anchor, season, episode, local }
}

export type AlertCard = Card & Pick<Detail, 'relations'>
export function sequelOf(card: AlertCard | undefined, last: Media, owned: Set<number>) {
  if (!card || card.status !== 'FINISHED' || card.episodes !== last.episode) return
  const next = related(card, 'SEQUEL')
  if (next && typeof next.id === 'number' && next.id !== card.id && !owned.has(next.id)) return next
}

export const releaseWindow = 7 * 86400

// AniList uses seconds. Keep only the newest release, including when a batch airs together.
export function latestReleases(rows: Day['airingSchedules'], now: number) {
  const releases = new Map<Card['id'], Airing>()
  for (const row of rows) {
    if (!row.media || row.airingAt > now / 1000 || row.airingAt <= now / 1000 - releaseWindow) continue
    const last = releases.get(row.media.id)
    if (!last || row.episode > last.episode) releases.set(row.media.id, row)
  }
  return releases
}

export function episodeAlert(
  n: number,
  local: Media | undefined,
  release: Airing | undefined,
  played: number,
) {
  if (release?.episode !== n || played > release.airingAt * 1000) return
  return local ? 'ready' : 'aired'
}
