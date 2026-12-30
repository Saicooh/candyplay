import type { LinkedCard } from '../lib/continuations'
import { load } from './api'

export async function linkedCards(ids: number[], signal: AbortSignal, withSequels: boolean) {
  const batch = withSequels ? 10 : 30
  const cards: LinkedCard[] = []
  const unique = [...new Set(ids)].sort((a, b) => a - b)
  for (let i = 0; i < unique.length; i += batch) {
    const result = await load(
      'browse',
      { ids: unique.slice(i, i + batch), page: 1, withSequels },
      signal,
    )
    cards.push(...result.Page.media)
  }
  return cards
}
