import type { Catalog } from '../discovery/anime.ts'
import type { Entry, Provider } from './lists.ts'

type Progress = Pick<Entry, 'status' | 'progress'>
export type ListChange = {
  title: string
  provider: Provider
  mediaId: number
  before: Progress | null
  after: Progress
}
type Lookup = (malIds: number[], page: number) => Promise<Catalog>

const progressOf = ({ status, progress }: Entry): Progress => ({ status, progress })
export const differentRun = (a: Progress, b: Progress) =>
  (a.status === 'rewatching') !== (b.status === 'rewatching')

// Only AniList provides the link between the two catalogs. Never infer it from a title.
export async function planMerge(mal: Entry[], anilist: Entry[], lookup: Lookup) {
  const changes: ListChange[] = []
  const skipped: string[] = []
  const byMal = new Map<number, Entry>()
  const ambiguous = new Set<number>()
  const known = new Set(anilist.map((entry) => entry.id))
  for (const entry of anilist) {
    if (!entry.malId) skipped.push(entry.title)
    else if (byMal.has(entry.malId)) ambiguous.add(entry.malId)
    else byMal.set(entry.malId, entry)
  }

  function copy(provider: Provider, mediaId: number, from: Entry, to?: Entry, total = to?.total) {
    // Finishing a series with a different episode count would silently change the preview.
    if (total && (from.progress > total || (from.status === 'finished' && from.progress !== total))) {
      skipped.push(from.title)
      return
    }
    changes.push({
      title: from.title,
      provider,
      mediaId,
      before: to ? progressOf(to) : null,
      after: progressOf(from),
    })
  }

  const missing: Entry[] = []
  for (const entry of mal) {
    const other = byMal.get(entry.id)
    byMal.delete(entry.id)
    if (!other && entry.status === 'rewatching') skipped.push(entry.title)
    else if (!other) missing.push(entry)
    else if (ambiguous.has(entry.id)) skipped.push(entry.title)
    // A rewatch restarts the episode count, so it can't be compared with a first watch.
    else if (differentRun(entry, other)) skipped.push(entry.title)
    else if (entry.progress > other.progress) copy('anilist', other.id, entry, other)
    else if (other.progress > entry.progress) copy('mal', entry.id, other, entry)
    // With equal counts, keep each account's own status.
  }
  for (const [id, entry] of byMal) {
    if (ambiguous.has(id) || entry.status === 'rewatching') skipped.push(entry.title)
    else copy('mal', id, entry)
  }

  // Resolve MAL-only entries in batches, including the case of multiple matches for one ID.
  for (let i = 0; i < missing.length; i += 30) {
    const batch = missing.slice(i, i + 30)
    const ids = batch.map((entry) => entry.id)
    const matches = new Map<number, { id: number; total: number | null }>()
    for (let page = 1; ; page++) {
      const { media, pageInfo } = await lookup(ids, page)
      for (const card of media) {
        if (!card.idMal || !ids.includes(card.idMal)) continue
        const id = card.id
        if (typeof id !== 'number' || id <= 0 || known.has(id) || matches.has(card.idMal))
          ambiguous.add(card.idMal)
        else matches.set(card.idMal, { id, total: card.episodes })
      }
      if (!pageInfo.hasNextPage) break
    }
    for (const entry of batch) {
      const match = matches.get(entry.id)
      if (match && !ambiguous.has(entry.id)) copy('anilist', match.id, entry, undefined, match.total)
      else skipped.push(entry.title)
    }
  }
  return { changes, skipped }
}
