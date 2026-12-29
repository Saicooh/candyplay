import { episodeAt } from '../lib/lists'
import { library } from '../state/library.svelte'
import { lists, onList } from '../state/tracking.svelte'
import { discovery } from './state.svelte'
import type { Card } from './anime'

export type Filter = 'all' | 'mine' | 'outside' | 'available'

export function matches(card: Card, filter: Filter, episode?: number) {
  if (!discovery.visible(card)) return false
  if (filter === 'available') {
    const local = discovery.local.get(card.id)
    const file = episode === undefined ? local?.episode : episodeAt(local, episode)
    return !!file && !library.unavailable(file)
  }
  if (filter === 'all') return true
  if (filter === 'mine') return onList(card)
  // Incomplete pages don't establish that a title is absent.
  return !lists.some((l) => l.accountId && (l.loading || l.error)) && !onList(card)
}
