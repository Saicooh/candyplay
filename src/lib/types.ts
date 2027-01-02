import type { Tune } from './tuning'

export type Track = {
  type: 'audio' | 'sub'
  id: number
  lang: string
  title: string
  codec: string
  default: boolean
  forced: boolean
  external: boolean
  channels: number
}
export type Info = { tracks: Track[]; duration: number; width: number; height: number; fps: number }
export type Picked = {
  lang?: string
  region?: string
  title?: string
  id?: number
  signs?: boolean
  off?: boolean
}
export type Choice = {
  audio?: Picked
  sub?: Picked
  smooth?: boolean
  scale?: string
  tune?: Partial<Tune>
}
export type Media = {
  /** Demo files have no database IDs. Unidentified files have no logical owner yet. */
  seriesId?: number | null
  episodeId?: number | null
  kind?: string
  sample?: {
    poster: string
    banner?: string
    day?: string
    logo?: string
    frame?: string
    aliases: string[]
    detail?: { title: string; text?: string }
  }
  id: number
  path: string
  folder: number | null
  title: string
  season: number
  episode: number
  duration: number
  position: number
  played: number
  reviewed: number
  seconds?: number
  watched: boolean
  /** Derived from the skip preference and guide, never written as watched. */
  omitted?: boolean
  missing: boolean
  unsure: boolean
  choice?: Choice | null
  sub?: string | null
  /** Each file retains its own progress when an episode has multiple versions. */
  variants?: Media[]
}
export type Folder = { id: number; path: string; online: boolean; deep: boolean; watching?: boolean }
export type SeriesNote = { title: string; paused: boolean; cover: string | null }
type SeasonNote = { title: string; season: number; total: number }
export type Snapshot = {
  revision?: number
  base?: number | null
  removed?: number[]
  metadata?: boolean
  items: Media[]
  folders: Folder[]
  choices: Record<string, Choice>
  series: SeriesNote[]
  seasons: SeasonNote[]
  opened?: number
  warnings?: string[]
}
export type Status = 'watching' | 'pending' | 'paused' | 'finished'
export type Series = {
  title: string
  items: Media[]
  current: Media
  gap?: string
  played: number
  status: Status
}

export type Defect = { id: number; at: number; profile: string; file: string; created: number }
export type Marked = {
  id: number
  intro: [from: number, to: number] | null
  ending: [from: number, to: number] | null
  failed: boolean
}

export type Trouble = { kind: 'newer' | 'damaged' | 'missing' | 'failed'; error: string }
/** A copy that Candyplay made without being asked. */
export type AutoCopy = {
  name: string
  created: number
  update: boolean
  version: string
  episodes: number
  watched: number
}
export type Comparison = {
  path: string
  created: number
  total: number
  fresh: number
  absent: number
  conflicts: number
  examples: {
    title: string
    season: number
    episode: number
    mine: [position: number, watched: boolean]
    copy: [position: number, watched: boolean]
  }[]
  scenes: number
  collections: number
  orders: number
}
