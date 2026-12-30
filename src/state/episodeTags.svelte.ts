import { invoke } from '@tauri-apps/api/core'
import { seasonIds } from '../lib/activity'
import { identity } from '../lib/artwork'
import { EpisodeGuide, moveLabels, readLabels, setLabel, type Guide, type Tag } from '../lib/episodeTags'
import { t } from '../lib/i18n'
import type { Media } from '../lib/types'
import { artwork } from './artwork.svelte'
import { native } from './native'
import { notices } from './notices.svelte'
import { preferences } from './preferences.svelte'

export const guide = new EpisodeGuide((id, offset) => invoke<Guide>('episode_tags', { id, offset }))

const key = 'episodeLabels'
let choices = $state.raw(readLabels(localStorage.getItem(key)))
export const overrides = (m: Media) => (m.id > 0 ? choices.get(identity(m)) : undefined)
export function correct(m: Media, tag?: Tag) {
  const next = setLabel(choices, identity(m), m.episode, tag)
  localStorage.setItem(key, JSON.stringify([...next]))
  choices = next
}

export function remapLabels(before: Media[], after: Media[]) {
  const next = moveLabels(choices, before, after)
  if (next === choices) return
  choices = next
  try {
    localStorage.setItem(key, JSON.stringify([...next]))
  } catch {
    notices.show(t('dialogs.episodeTag.error'))
  }
}

export function guideId(m: Media) {
  if (!native || !preferences.saved.metadata || !m.season || m.unsure || m.id <= 0) return
  return seasonIds(artwork.of(m)).mal ?? undefined
}
