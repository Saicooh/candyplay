import { malKey, type Card, type Catalog } from './anime.ts'
import { t } from '../lib/i18n.ts'

export const categories = ['all', 'tv', 'movie', 'ova', 'special'] as const
export type MalCategory = (typeof categories)[number]

type RankedAnime = {
  ranking: { rank: number }
  node: {
    id: number
    title: string
    alternative_titles?: { en?: string; ja?: string }
    main_picture?: { medium?: string; large?: string }
    nsfw: string
    rating?: string
    mean?: number
    media_type?: string
    status?: string
    start_date?: string
    num_episodes?: number
    genres?: { name: string }[]
    synopsis?: string
  }
}
export type MalPage = { data: RankedAnime[]; paging?: { next?: string } }

const statuses: Record<string, string> = {
  finished_airing: 'FINISHED',
  currently_airing: 'RELEASING',
  not_yet_aired: 'NOT_YET_RELEASED',
}

export function malCatalog(result: MalPage): { Page: Catalog } {
  if (!Array.isArray(result?.data)) throw t('native.mal.response')
  const media: Card[] = []
  const ids = new Set<number>()
  for (const item of result.data) {
    const a = item?.node
    const rank = item?.ranking?.rank
    if (!Number.isSafeInteger(a?.id) || a.id <= 0 || !a.title || !Number.isSafeInteger(rank) || rank < 1)
      throw t('native.mal.response')
    if (ids.has(a.id) || !['white', 'gray'].includes(a.nsfw) || a.rating === 'rx') continue
    ids.add(a.id)
    const [year, month, day] = (a.start_date ?? '').split('-').map(Number)
    const poster = [a.main_picture?.large, a.main_picture?.medium].find((url) =>
      url?.startsWith('https://cdn.myanimelist.net/images/anime/'),
    )
    media.push({
      id: malKey(a.id),
      idMal: a.id,
      isAdult: false,
      mal: { rank, genres: a.genres?.map((g) => g.name) ?? [], description: a.synopsis || null },
      title: {
        romaji: a.title,
        english: a.alternative_titles?.en || null,
        native: a.alternative_titles?.ja || null,
      },
      coverImage: { extraLarge: poster ?? null },
      averageScore: a.mean ? a.mean * 10 : null,
      format: a.media_type && a.media_type !== 'unknown' ? a.media_type.toUpperCase() : null,
      episodes: a.num_episodes || null,
      status: statuses[a.status ?? ''] ?? null,
      startDate: { year: year || null, month: month || null, day: day || null },
      nextAiringEpisode: null,
    })
  }
  return { Page: { media, pageInfo: { hasNextPage: !!result.paging?.next } } }
}
