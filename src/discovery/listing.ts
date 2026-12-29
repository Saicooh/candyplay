import type { Entry, Provider } from '../lib/lists.ts'
import type { Card, Catalog } from './anime.ts'

type Source = { provider: Provider; entries: Pick<Entry, 'id' | 'malId'>[] }
/** `rest` holds AniList entries that MyAnimeList IDs cannot find. */
export type Ids = { ids?: number[]; malIds?: number[]; notIds?: number[]; rest?: number[] }

/** AniList needs every condition to match, so its own IDs and MyAnimeList's cannot be combined. */
export function listed(sources: Source[]): Ids {
  const of = (provider: Provider) => sources.find((s) => s.provider === provider)?.entries ?? []
  const anilist = of('anilist')
  const mal = of('mal')
  const linked = new Set(anilist.flatMap((e) => e.malId ?? []))
  if (mal.every((e) => linked.has(e.id))) return { ids: anilist.map((e) => e.id) }
  return {
    malIds: [...new Set([...mal.map((e) => e.id), ...linked])],
    rest: anilist.filter((e) => !e.malId).map((e) => e.id),
  }
}

/** The most pages to read in a row when a filter leaves them empty. */
export const REACH = 5
export async function scan(
  read: (page: number) => Promise<Catalog>,
  from: number,
  keep: (a: Card) => boolean,
) {
  for (let page = from; ; page++) {
    const catalog = await read(page)
    if (catalog.media.some(keep) || !catalog.pageInfo.hasNextPage || page - from >= REACH - 1)
      return { ...catalog, page }
  }
}
