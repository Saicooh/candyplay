import { invoke } from '@tauri-apps/api/core'
import { untrack } from 'svelte'
import { preferences } from './preferences.svelte'
import { sameEntry, type Activity, type Change, type Receipt } from '../lib/activity'
import type { Entry, Page, Provider } from '../lib/lists'
import type { ListChange } from '../lib/merge'
import type { Card } from '../discovery/anime'
export type { Provider }
type Completion = { title: string; season: number; id: number }
type Command = 'status' | 'connect' | 'disconnect' | 'sync'
type Pending = { title: string; season: number; episode: number }
type Status = {
  accountId: number | null
  user: string | null
  changes?: { updated: boolean; completed: Completion[] }
  configured: boolean
  pending: Pending[]
  recent: Receipt[]
  issue: string | null
}

export class ListSync {
  constructor(
    readonly provider: Provider,
    readonly name: string,
  ) {}

  accountId = $state<number | null>(null)
  user = $state<string | null>(null)
  configured = $state(false)
  pending = $state.raw<Pending[]>([])
  recent = $state.raw<Receipt[]>([])
  notify = $state(0)
  issue = $state<string | null>(null)
  busy = $state<Command | null>(null)
  private again = false

  entries = $state.raw<Entry[]>([])
  scale = $state('POINT_10')
  loading = $state(false)
  error = $state('')
  completed = $state.raw<Completion[]>([])
  private generation = 0
  private observers = 0
  private loaded = 0
  private ids = $derived(new Set(this.entries.map((e) => e.id)))
  private malIds = $derived(new Set(this.entries.map((e) => e.malId)))

  includes(card: Card) {
    if (this.provider === 'mal') return !!card.idMal && this.ids.has(card.idMal)
    if (typeof card.id === 'number') return this.ids.has(card.id)
    return !!card.idMal && this.malIds.has(card.idMal)
  }

  observe() {
    this.observers++
    void this.read()
    return () => {
      if (!--this.observers && this.loading) {
        this.generation++
        this.loading = false
      }
    }
  }

  refresh(clear = false) {
    this.generation++
    this.loaded = 0
    this.loading = false
    this.error = ''
    if (clear) {
      this.entries = []
      this.completed = []
    }
    if (this.observers) void this.read()
  }

  private async *pages(accountId: number) {
    const items = new Map<number, Entry>()
    for (let page = 1; ; page++) {
      const result = await invoke<Page>('tracking_page', { provider: this.provider, accountId, page })
      const previous = items.size
      for (const item of result.items) items.set(item.id, item)
      if (result.more && items.size === previous && result.items.length) throw new Error(this.name)
      yield { items, format: result.format }
      if (!result.more) return
    }
  }

  // A merge needs every page, even if the visible list is filtered or cached.
  async snapshot(accountId: number, signal: AbortSignal) {
    let entries: Map<number, Entry> | undefined
    for await (const { items } of this.pages(accountId)) {
      signal.throwIfAborted()
      entries = items
    }
    return entries ? [...entries.values()] : []
  }

  private async read() {
    const accountId = this.accountId
    if (!accountId || this.loading || Date.now() - this.loaded < 300000) return
    const turn = ++this.generation
    this.loading = true
    this.error = ''
    try {
      for await (const { items, format } of this.pages(accountId)) {
        if (turn !== this.generation || this.accountId !== accountId) return
        this.scale = format
        this.entries = [...items.values()]
      }
      if (turn === this.generation) this.loaded = Date.now()
    } catch (e) {
      if (turn === this.generation) this.error = String(e)
    } finally {
      if (turn === this.generation) this.loading = false
    }
  }

  async merge(accountId: number, { mediaId, before, after }: ListChange) {
    // A deliberate rollback or status-only edit goes through the full revision-checked
    // editor. Automatic list merges still cannot reduce progress.
    if (before && after.progress <= before.progress) {
      if (accountId !== this.accountId) return false
      const live = await this.activity(mediaId)
      if (
        accountId !== this.accountId ||
        live.progress !== before.progress ||
        live.status !== before.status ||
        (live.total &&
          (after.progress > live.total ||
            (after.status === 'finished' && after.progress !== live.total)))
      )
        return false
      const result = await this.activity(mediaId, {
        before: live,
        status: after.status,
        fields: { progress: after.progress },
      })
      return result.status === after.status && result.progress === after.progress
    }
    const result = await invoke<Activity>('tracking_merge', {
      provider: this.provider,
      accountId,
      mediaId,
      before,
      after,
    })
    if (this.accountId === accountId) {
      const previous = this.recent.find((r) => r.after.mediaId === mediaId)
      if (previous && !sameEntry(previous.after, result)) this.forget(previous.key)
      if (result.details.score || result.status !== 'finished')
        this.completed = this.completed.filter((c) => c.id !== mediaId)
    }
    return result.status === after.status && result.progress === after.progress
  }

  async activity(mediaId: number, change?: Change) {
    const accountId = this.accountId
    const previous = this.recent.find((r) => r.after.mediaId === mediaId)
    const result = await invoke<Activity>('tracking_activity', {
      provider: this.provider,
      accountId,
      mediaId,
      change,
    })
    if (previous && !sameEntry(previous.after, result)) this.forget(previous.key)
    if (change && this.accountId === accountId) {
      if (!change.before.status || this.loading) this.refresh()
      else if (result.status) {
        const status = result.status
        this.entries = this.entries.map((item) =>
          item.id !== mediaId
            ? item
            : {
                ...item,
                status,
                progress: result.progress,
                score: result.details.score,
                updated: this.provider === 'mal' ? new Date().toISOString() : String(Date.now() / 1000),
              },
        )
      }
      if (result.details.score || result.status !== 'finished')
        this.completed = this.completed.filter((c) => c.id !== mediaId)
    }
    return result
  }

  async undo(key: number) {
    const current = await invoke<Activity>('tracking_undo', {
      provider: this.provider,
      accountId: this.accountId,
      key,
    })
    this.forget(key)
    this.completed = this.completed.filter((c) => c.id !== current.mediaId)
    this.refresh()
    return current
  }

  private forget(key: number) {
    this.recent = this.recent.filter((item) => item.key !== key)
    if (this.notify === key) this.notify = 0
  }

  // Check the queue again if another episode finishes during a sync.
  sync() {
    if (this.busy) this.again = true
    else void this.run(preferences.saved.manualSync ? 'status' : 'sync')
  }

  async run(command: Command, job?: Pending, discard = false) {
    if (this.busy) return
    this.busy = command
    this.issue = null
    try {
      const approval = job && { ...job, account: this.accountId, discard }
      if (command === 'sync' && preferences.saved.manualSync && !approval) return
      const status = await invoke<Status>(`tracking_${command}`, { provider: this.provider, approval })
      const { changes, ...info } = status
      const previous = this.accountId
      if (previous !== status.accountId) this.notify = 0
      const latest = info.recent[0]
      if (command === 'sync' && latest && latest.key > (this.recent[0]?.key ?? 0))
        this.notify = latest.key
      Object.assign(this, info)
      if (previous !== this.accountId || command === 'disconnect') this.refresh(true)
      else if (command === 'connect' || changes?.updated) this.refresh()
      if (changes?.completed.length && this.accountId === previous)
        this.completed = [...this.completed, ...changes.completed]
      if (this.pending.length && command !== 'sync' && !preferences.saved.manualSync) this.again = true
    } catch (e) {
      this.issue = String(e)
    } finally {
      this.busy = null
      if (this.again) {
        this.again = false
        if (command !== 'disconnect') this.sync()
      }
    }
  }
}

export const trackers = {
  mal: new ListSync('mal', 'MyAnimeList'),
  anilist: new ListSync('anilist', 'AniList'),
}
export const lists = Object.values(trackers)

export function observeLists() {
  const release = untrack(() => lists.map((l) => l.observe()))
  return () => release.forEach((stop) => stop())
}

export function onList(card: Card) {
  return lists.some((l) => l.accountId && l.includes(card))
}
