import { invoke } from '@tauri-apps/api/core'
import { native } from '../state/native'
import { t } from '../lib/i18n'
import type { Home, Day, Catalog, Detail } from './anime'
import card from './card.graphql?raw'
import home from './home.graphql?raw'
import day from './day.graphql?raw'
import browse from './browse.graphql?raw'
import detail from './detail.graphql?raw'

type Results = { home: Home; day: { today: Day }; browse: { Page: Catalog }; detail: { Media: Detail } }
type Feed = keyof Results
export type Variables = Record<string, unknown>
const cache = new Map<string, { until: number; value: Promise<unknown> }>()

async function request(feed: Feed, variables: Variables) {
  if (native) return invoke('discover', { feed, variables })
  // Browser preview uses the same public operations as the desktop app.
  const query = { home, day, browse, detail }[feed] + '\n' + card
  const response = await fetch('https://graphql.anilist.co', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ query, variables }),
    signal: AbortSignal.timeout(16000),
  })
  if (!response.ok)
    throw t(response.status === 429 ? 'native.anilist.busy' : 'native.anilist.unreachable')
  const result = await response.json()
  if (result.errors?.length || !result.data) throw t('native.anilist.failed')
  return result.data
}

export function load<K extends Feed>(feed: K, variables: Variables): Promise<Results[K]> {
  const key = JSON.stringify([feed, variables])
  const entry = cache.get(key)
  if (entry && entry.until > Date.now()) return entry.value as Promise<Results[K]>
  const value = request(feed, variables).catch((error) => {
    cache.delete(key)
    throw error
  })
  if (cache.size >= 48) cache.delete(cache.keys().next().value!)
  cache.set(key, { until: Date.now() + 15 * 60000, value })
  return value as Promise<Results[K]>
}

export function openTrailer(id: string) {
  if (!/^[\w-]{11}$/.test(id)) return
  if (native) return invoke('trailer', { id })
  window.open('https://www.youtube.com/watch?v=' + id, '_blank', 'noopener,noreferrer')
}
