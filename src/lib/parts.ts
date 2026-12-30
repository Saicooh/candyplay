import type { Detail } from '../discovery/anime.ts'
import type { Media } from './types.ts'

export type Part = {
  id: number
  title: string
  season: number
  start: number
  end: number
  count: number
}
type DetailOf = (id: number) => Promise<Detail>

// Follow a single TV/ONA chain, ignoring films, recaps and ambiguous branches.
// The offset is based on catalog totals, never on how many files happen to be present.
export async function suggestParts(items: Media[], id: number, detail: DetailOf) {
  if (!items.length || !items[0].season) return []
  const first = items[0],
    last = items[items.length - 1]
  const seen = new Set<number>()
  const parts: Part[] = []
  let season = first.season,
    start = 1
  let card = await detail(id)
  if (card.id !== id) return []
  if (season > 1 && card.episodes && first.episode > 1 && last.episode > card.episodes) {
    // For S02E13..24 linked to the second entry, count its prequels first.
    let previous = card
    for (let i = 1; i < season && i <= 20; i++) {
      const pre = related(previous, 'PREQUEL')
      if (!pre?.episodes || typeof pre.id !== 'number' || seen.has(pre.id)) return []
      seen.add(pre.id)
      start += pre.episodes
      if (first.episode === start || (first.episode >= start && last.episode < start + card.episodes))
        break
      previous = await detail(pre.id)
    }
    if (first.episode < start) return []
  }
  while (typeof card.id === 'number' && card.episodes && !seen.has(card.id) && parts.length < 20) {
    seen.add(card.id)
    const end = start + card.episodes - 1
    const count = items.filter((m) => m.episode >= start && m.episode <= end).length
    if (count)
      parts.push({
        id: card.id,
        title: card.title.romaji || card.title.english || first.title,
        season,
        start,
        end,
        count,
      })
    if (end >= last.episode) return parts.some((p) => p.start !== 1) ? parts : []
    const next = related(card, 'SEQUEL')
    if (!next || typeof next.id !== 'number' || seen.has(next.id)) return []
    card = await detail(next.id)
    if (card.id !== next.id) return []
    season++
    start = end + 1
  }
  return []
}
export function related(card: Pick<Detail, 'relations'>, relation: string) {
  const edges =
    card.relations?.edges.filter(
      (e) =>
        e?.relationType === relation &&
        e.node?.type === 'ANIME' &&
        e.node.isAdult === false &&
        ['TV', 'TV_SHORT', 'ONA'].includes(e.node.format ?? ''),
    ) ?? []
  return edges.length === 1 ? edges[0]?.node : undefined
}
