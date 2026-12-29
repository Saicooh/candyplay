import { invoke } from '@tauri-apps/api/core'
import { sameEntry, type Activity, type Change, type Receipt } from '../lib/activity'

export type Provider = 'mal' | 'anilist'
type Command = 'status' | 'connect' | 'disconnect' | 'sync'
type Pending = { title: string; season: number; episode: number }
type Status = {
  accountId: number | null
  user: string | null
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

  async activity(mediaId: number, change?: Change) {
    const previous = this.recent.find((r) => r.after.mediaId === mediaId)
    const current = await invoke<Activity>('tracking_activity', {
      provider: this.provider,
      accountId: this.accountId,
      mediaId,
      change,
    })
    if (previous && !sameEntry(previous.after, current)) this.forget(previous.key)
    return current
  }

  async undo(key: number) {
    const current = await invoke<Activity>('tracking_undo', {
      provider: this.provider,
      accountId: this.accountId,
      key,
    })
    this.forget(key)
    return current
  }

  private forget(key: number) {
    this.recent = this.recent.filter((item) => item.key !== key)
    if (this.notify === key) this.notify = 0
  }

  // Check the queue again if another episode finishes during a sync.
  sync() {
    if (this.busy) this.again = true
    else void this.run('sync')
  }

  async run(command: Command) {
    if (this.busy) return
    this.busy = command
    this.issue = null
    try {
      const status = await invoke<Status>(`tracking_${command}`, { provider: this.provider })
      if (this.accountId !== status.accountId) this.notify = 0
      const latest = status.recent[0]
      if (command === 'sync' && latest && latest.key > (this.recent[0]?.key ?? 0))
        this.notify = latest.key
      Object.assign(this, status)
      if (this.pending.length && command !== 'sync') this.again = true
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
