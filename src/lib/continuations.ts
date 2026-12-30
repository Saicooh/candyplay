import type { Card, Detail } from '../discovery/anime.ts'

export type LinkedCard = Card & Pick<Detail, 'relations'>
export function continuations(cards: LinkedCard[], exclude: (a: Card) => boolean) {
  const seen = new Set(cards.map((c) => c.id))
  const result: { anime: Card; source: Card }[] = []
  for (const source of cards) {
    for (const edge of source.relations?.edges ?? []) {
      const anime = edge?.node
      if (
        edge?.relationType !== 'SEQUEL' ||
        !anime ||
        anime.type !== 'ANIME' ||
        anime.isAdult ||
        !['FINISHED', 'RELEASING'].includes(anime.status ?? '') ||
        seen.has(anime.id) ||
        exclude(anime)
      )
        continue
      seen.add(anime.id)
      result.push({ anime, source })
    }
  }
  return result
}

export function aired(card: Card | undefined, now: number) {
  if (!card) return 0
  if (card.status === 'FINISHED') return card.episodes ?? 0
  const next = card.nextAiringEpisode
  return next ? next.episode - Number(next.airingAt * 1000 > now) : 0
}
