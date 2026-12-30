import type { Card, Detail } from '../discovery/anime.ts'
import { related } from './parts.ts'
import type { Media, Series } from './types.ts'

export function following(
  s: Series,
  unavailable: (m: Media) => boolean,
  totalOf: (m: Media) => number | undefined | null = () => undefined,
) {
  if (s.status === 'paused') return
  const last = s.items.filter((m) => m.watched && m.season > 0).at(-1)
  if (!last) return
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

export function episodeAlert(n: number, local: Media | undefined, card: Card | undefined, now: number) {
  if (local) return 'ready'
  const next = card?.nextAiringEpisode
  if (next?.episode === n && next.airingAt * 1000 > now)
    return next.airingAt * 1000 - now <= 7 * 86400000 ? 'soon' : undefined
  if (
    (next && (next.episode > n || (next.episode === n && next.airingAt * 1000 <= now))) ||
    (card?.status === 'FINISHED' && card.episodes && card.episodes >= n)
  )
    return 'aired'
}
