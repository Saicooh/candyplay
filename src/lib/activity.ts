import type { Card } from '../discovery/anime.ts'
import type { Anime } from './artwork.ts'

export const states = ['pending', 'watching', 'paused', 'dropped', 'finished', 'rewatching'] as const
export type WatchState = (typeof states)[number]
export type Details = {
  score: number
  format: string
  start: string
  finish: string
  repeat: number
  notes: string
}
export type Fields = Partial<Omit<Details, 'format'> & { progress: number }>
export type Change = { before: Activity; status: WatchState; fields: Fields }
export type Activity = {
  details: Details
  mediaId: number
  status: WatchState | null
  progress: number
  total: number | null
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
