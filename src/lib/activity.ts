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
  revision?: string
  details: Details
  mediaId: number
  status: WatchState | null
  progress: number
  total: number | null
}
export type Receipt = {
  key: number
  at: number
  title: string
  season: number
  before: Activity
  after: Activity
}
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
    a.revision === b.revision &&
    a.details.score === b.details.score &&
    a.details.format === b.details.format &&
    a.details.start === b.details.start &&
    a.details.finish === b.details.finish &&
    a.details.notes === b.details.notes &&
    a.details.repeat === b.details.repeat
  )
}

export function editActivity(
  before: Activity,
  status: WatchState,
  progress: number,
  score: number,
  extra?: Pick<Details, 'start' | 'finish' | 'notes' | 'repeat'>,
): Change {
  const fields: Fields = {}
  if (progress !== before.progress) fields.progress = progress
  if (score !== before.details.score) fields.score = score
  if (extra) {
    if (extra.start && extra.start !== before.details.start) fields.start = extra.start
    if (extra.finish && extra.finish !== before.details.finish) fields.finish = extra.finish
    if (extra.notes !== before.details.notes) fields.notes = extra.notes
    if (extra.repeat !== before.details.repeat) fields.repeat = extra.repeat
  }
  return { before, status, fields }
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
