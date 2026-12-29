import type { Card } from '../discovery/anime.ts'
import type { Anime } from './artwork.ts'

export const states = ['pending', 'watching', 'paused', 'dropped', 'finished', 'rewatching'] as const
export type WatchState = (typeof states)[number]
export const scales = {
  POINT_10: { max: 10, step: 1 },
  POINT_10_DECIMAL: { max: 10, step: 0.1 },
  POINT_100: { max: 100, step: 1 },
  POINT_5: { max: 5, step: 1 },
  POINT_3: { max: 3, step: 1 },
}
export type Activity = {
  mediaId: number
  status: WatchState | null
  progress: number
  total: number | null
  score: number
  scale: keyof typeof scales
  revision: string | null
}
export type Change = {
  before: Activity
  status: WatchState
  progress?: number
  score?: number
}
export type Receipt = { key: number; title: string; season: number; before: Activity; after: Activity }
export type Review = {
  title: string
  season: number
  ids: ListIds
  undo: boolean
}

export function sameEntry(a: Activity, b: Activity) {
  return (
    a.mediaId === b.mediaId &&
    a.status === b.status &&
    a.progress === b.progress &&
    a.total === b.total &&
    a.score === b.score &&
    a.scale === b.scale &&
    a.revision === b.revision
  )
}

export function editActivity(before: Activity, status: WatchState, progress: number, score: number) {
  const change: Change = { before, status }
  if (progress !== before.progress) change.progress = progress
  if (score !== before.score) change.score = score
  return change
}
export type ListIds = { mal?: number | null; anilist?: number | null }
export type Lookup = { busy: boolean; error: string; retry: () => void }

export function cardIds(card: Card, detail?: Card | null): ListIds {
  if (typeof card.id === 'number') {
    return { anilist: card.id, mal: detail?.id === card.id ? detail.idMal : card.idMal }
  }
  // A MAL ranking can open before AniList has resolved its own ID.
  const anilist =
    card.idMal && detail?.idMal === card.idMal && typeof detail.id === 'number' ? detail.id : null
  return { mal: card.idMal, anilist }
}

export function seasonIds(info?: Anime | null): ListIds {
  // A cover shared by multiple seasons is insufficient to update a list.
  if (info?.selection.source !== 'anilist' || !info.linkedId || info.linkedId !== info.selection.id)
    return {}
  return { anilist: info.linkedId, mal: info.malId }
}
