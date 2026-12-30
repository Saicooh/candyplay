import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { SvelteMap } from 'svelte/reactivity'
import { identity, type Anime, type Selection } from '../lib/artwork'
import type { Media, Series } from '../lib/types'
import { lists } from './tracking.svelte'
import { native } from './native'
import { preferences, type TokenSource } from './preferences.svelte'

type RecordArt = { title: string; season: number; anime: Anime | null; stale: boolean; pinned: boolean }
export function asset(path: string) {
  // Passing the full path to convertFileSrc would encode the slashes.
  const [kind, ...parts] = path.split('/')
  return [convertFileSrc(kind, 'cover'), ...parts.map(encodeURIComponent)].join('/')
}
export const cached = (file?: string) => (file ? asset('artwork/' + file) : '')

class Artwork {
  private data = new SvelteMap<string, Anime | null>()
  private jobs = new Map<string, Media>()
  private checked = new Set<string>()
  private pins = new Map<string, Selection>()
  private revisions = new Map<string, number>()
  private busy = false
  private init?: Promise<void>
  private tokenRevision = 0
  tmdb = $derived(preferences.tokenSource === 'saved' || preferences.tokenSource === 'environment')
  remaining = $state(0)
  issue = $state('')
  matching = $state('')
  of = (m: Media) => (m.id > 0 ? this.data.get(identity(m)) : undefined)
  detail = (m: Media) => m.sample?.detail ?? this.of(m)?.details[m.episode]
  // Look up an entry again if it was saved before a field existed.
  private async refresh(m: Media, incomplete: (anime: Anime) => boolean) {
    await this.init
    const anime = this.of(m)
    if (!anime || !incomplete(anime) || this.matching === identity(m)) return
    await this.resolve(m, this.pins.get(identity(m)), true)
  }
  // Older entries have only a local filename. Discord needs the poster URL.
  refreshPoster = (m: Media) => this.refresh(m, (a) => !!a.poster && a.posterUrl === undefined)
  // A null ID means the season is not on MyAnimeList. Older entries have no value.
  refreshMalId = (m: Media) => this.refresh(m, (a) => !!a.linkedId && a.malId === undefined)

  rename(from: string, to: string) {
    const prefix = from.toLowerCase() + '\0'
    if (from.toLowerCase() === to.toLowerCase()) return
    for (const key of [...this.data.keys()]) {
      if (!key.startsWith(prefix)) continue
      const next = to.toLowerCase() + '\0' + key.slice(prefix.length)
      if (!this.data.has(next)) {
        this.data.set(next, this.data.get(key)!)
        if (this.checked.has(key)) this.checked.add(next)
        const pin = this.pins.get(key)
        if (pin) this.pins.set(next, pin)
        this.revisions.set(next, (this.revisions.get(next) ?? 0) + 1)
      }
      this.data.delete(key)
      this.checked.delete(key)
      this.pins.delete(key)
    }
  }
  private async load() {
    const res = await invoke<{ items: RecordArt[]; tmdb: TokenSource }>('artwork_index')
    if (!preferences.tokenRevision) preferences.tokenSource = res.tmdb
    for (const row of res.items) {
      const key = identity(row)
      this.data.set(key, row.anime)
      if (!row.stale) this.checked.add(key)
      if (row.pinned) this.pins.set(key, row.anime?.selection ?? { source: 'local', id: 0 })
    }
  }
  async reloadParts() {
    await this.load()
  }

  async sync(series: Series[], focus: Media | undefined, enabled: boolean) {
    if (!native) return
    const revision = preferences.tokenRevision
    const init = (this.init ??= this.load().catch((e) => {
      this.issue = String(e)
    }))
    await init
    // Retry incomplete matches when TMDB becomes available, preserving manual selections.
    if (revision !== this.tokenRevision) {
      this.tokenRevision = revision
      if (this.tmdb) {
        for (const key of this.checked) {
          if (!this.pins.has(key) && !this.data.get(key)?.tmdb) this.checked.delete(key)
        }
      }
    }
    this.jobs.clear()
    if (enabled) {
      const consider = (m: Media) => {
        const key = identity(m)
        if (m.id > 0 && !m.unsure && !this.checked.has(key) && !this.jobs.has(key)) this.jobs.set(key, m)
      }
      if (focus) consider(focus)
      for (const s of series) consider(s.current)
      for (const s of series) for (const m of s.items) consider(m)
    }
    this.remaining = this.jobs.size
    if (!this.busy) void this.run()
  }
  private async run() {
    this.busy = true
    try {
      while (this.jobs.size && preferences.saved.metadata) {
        const [key, m] = this.jobs.entries().next().value!
        this.jobs.delete(key)
        if (this.checked.has(key)) continue
        this.checked.add(key)
        this.matching = key
        try {
          await this.resolve(m, this.pins.get(key), true)
          this.issue = ''
        } catch (e) {
          this.issue = String(e)
          this.checked.delete(key)
          await new Promise((resolve) => setTimeout(resolve, 3000))
        }
        this.remaining = this.jobs.size
      }
    } finally {
      this.matching = ''
      this.busy = false
      this.remaining = 0
    }
  }
  async resolve(m: Media, selection?: Selection, automatic = false) {
    const key = identity(m)
    const version = (this.revisions.get(key) ?? 0) + 1
    this.revisions.set(key, version)
    this.jobs.delete(key)
    const data = await invoke<Anime | null>('resolve_art', {
      id: m.id,
      selection: selection ?? null,
      automatic,
    })
    if (this.revisions.get(key) !== version) return
    this.checked.add(key)
    if (selection) this.pins.set(key, selection)
    else this.pins.delete(key)
    this.data.set(key, data)
    for (const list of lists) {
      if (list.pending.some((job) => identity(job) === key)) list.sync()
    }
    return data
  }
}
export const artwork = new Artwork()

const frames = new Map<string, Promise<string>>()
let decoding = 0
const waiting: (() => void)[] = []
export function frameFor(m: Media, mode: string, reveal: boolean, scan: number, alive: () => boolean) {
  const key = [m.id, m.path, m.watched, Math.floor(m.position), m.duration, mode, reveal, scan].join('|')
  const start = async () => {
    if (decoding >= 2) await new Promise<void>((done) => waiting.push(done))
    decoding++
    try {
      if (!alive()) return ''
      const file = await invoke<string | null>('episode_frame', { id: m.id, mode, reveal })
      return file ? asset('frames/' + file) : ''
    } catch {
      return ''
    } finally {
      decoding--
      waiting.shift()?.()
    }
  }
  let task = frames.get(key)
  if (!task) {
    task = start()
    frames.set(key, task)
    task.then((value) => {
      if (!value) frames.delete(key)
    })
    if (frames.size > 400) frames.delete(frames.keys().next().value!)
  }
  return task
}
