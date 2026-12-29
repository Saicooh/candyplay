import { artwork } from '../state/artwork.svelte'
import { seasonIds } from '../lib/activity'
import type { Media } from '../lib/types'
import type { Card } from './anime'

export function seasonCard(m: Media): Card | undefined {
  const a = artwork.of(m)
  const ids = seasonIds(a)
  if (!a || !ids.anilist) return
  return {
    id: ids.anilist,
    idMal: ids.mal ?? null,
    isAdult: false,
    title: { romaji: a.title || m.title, english: null, native: a.native },
    format: a.format,
    episodes: a.episodes,
    coverImage: { extraLarge: a.posterUrl ?? null },
    startDate: { year: a.year, month: null, day: null },
    averageScore: a.score,
    nextAiringEpisode: null,
    status: null,
  }
}
