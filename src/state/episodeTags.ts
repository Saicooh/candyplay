import { invoke } from '@tauri-apps/api/core'
import { seasonIds } from '../lib/activity'
import { EpisodeGuide, type Guide } from '../lib/episodeTags'
import type { Media } from '../lib/types'
import { artwork } from './artwork.svelte'
import { native } from './native'
import { preferences } from './preferences.svelte'

export const guide = new EpisodeGuide((id, offset) => invoke<Guide>('episode_tags', { id, offset }))

export function guideId(m: Media) {
  if (!native || !preferences.saved.metadata || !m.season || m.unsure || m.id <= 0) return
  return seasonIds(artwork.of(m)).mal ?? undefined
}
