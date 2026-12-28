import { invoke } from '@tauri-apps/api/core'

export type Provider = 'mal' | 'anilist'
type Command = 'status' | 'connect' | 'disconnect' | 'sync'
type Pending = { title: string; season: number; episode: number }
type Status = { user: string | null; configured: boolean; pending: Pending[]; issue: string | null }

export class ListSync {
  constructor(
    readonly provider: Provider,
    readonly name: string,
  ) {}

  user = $state<string | null>(null)
  configured = $state(false)
  pending = $state.raw<Pending[]>([])
  issue = $state<string | null>(null)
  busy = $state<Command | null>(null)
  private again = false

  // Si llega otro final durante el envío, leer la cola de nuevo al terminar.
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
