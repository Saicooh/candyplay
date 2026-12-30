import type { Card } from '../discovery/anime.ts'
import type { Media, Series } from './types.ts'

export function following(s: Series, unavailable: (m: Media) => boolean) {
  if (s.status === 'paused') return
  const last = s.items.filter((m) => m.watched && m.season > 0).at(-1)
  if (!last) return
  const episode = last.episode + 1
  const local = s.items.find((m) => m.season === last.season && m.episode === episode)
  if (local?.position || (local && unavailable(local))) return
  return { last, episode, local }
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
