import { invoke } from '@tauri-apps/api/core'
import { example } from '../lib/example'
import { mergeCatalog } from '../lib/catalog'
import { group, indexFiles, passed, sameEpisode, started } from '../lib/series'
import { indexTitles } from '../lib/titles'
import type { Choice, Media, Series, Snapshot } from '../lib/types'
import { notices } from './notices.svelte'
import { preferences } from './preferences.svelte'
import { artwork } from './artwork.svelte'
import { omitExtra } from './episodeTags.svelte'
import type { Tab } from './router.svelte'
const empty: Snapshot = { items: [], folders: [], choices: {}, series: [], seasons: [] }
const slug = (title: string) => title.toLocaleLowerCase()
function readHidden(key: string): Set<string> {
  try {
    const titles: unknown = JSON.parse(localStorage.getItem(key) ?? '[]')
    if (Array.isArray(titles)) return new Set(titles.filter((t) => typeof t === 'string'))
  } catch {
    // Invalid preferences should not prevent the library from opening.
  }
  return new Set()
}

/** Merge changes immutably so untouched files need no reactive proxies. */
class Library {
  starting = $state(false)
  own = $state.raw(empty)
  demo = $state.raw(empty)
  sample = $state(false)
  /** Invalidate cached covers after a rescan, even if the video paths stayed the same. */
  scans = $state(Date.now())
  db = $derived(this.sample ? this.demo : this.own)
  #offline = $derived(new Set(this.db.folders.filter((f) => !f.online).map((f) => f.id)))
  offline = (m: Media) => m.folder !== null && this.#offline.has(m.folder)
  unavailable = (m: Media) => m.missing || this.offline(m)

  series = $derived(
    group(this.db.items, this.db.series, (m) => !this.unavailable(m), {
      totalOf: (m) => this.seasonEnd(m),
      omit: preferences.saved.autoNext && preferences.saved.skipExtras ? omitExtra : undefined,
    }),
  )
  #hiddenKey = $derived(this.sample ? 'hiddenDemoSeries' : 'hiddenSeries')
  #hidden = $derived(readHidden(this.#hiddenKey))
  isHidden = (title: string) => this.#hidden.has(slug(title))
  visible = $derived(this.series.filter((s) => !this.isHidden(s.title)))
  hidden = $derived(this.series.filter((s) => this.isHidden(s.title)))

  setHidden(title: string, on: boolean, previous = title) {
    const next = new Set(this.#hidden)
    next.delete(slug(previous))
    if (on) next.add(slug(title))
    try {
      localStorage.setItem(this.#hiddenKey, JSON.stringify([...next]))
      this.#hidden = next
      return true
    } catch (e) {
      notices.fail(e)
      return false
    }
  }

  titles = $derived(indexTitles(this.series))
  filters = $derived<Tab[]>([
    'all',
    'watching',
    'pending',
    ...(this.visible.some((s) => s.status === 'paused') ? (['paused'] as const) : []),
    'finished',
  ])
  episodes = $derived.by(() => {
    const items: Media[] = []
    for (const s of this.series) for (const m of s.items) items.push(m)
    for (const m of this.db.items) if (m.unsure) items.push(m)
    return items
  })
  paths = $derived(
    indexFiles(
      this.episodes.filter((m) => m.unsure || !this.isHidden(m.title)),
      this.visible,
    ),
  )
  #byId = $derived.by(() => {
    const byId = new Map<number, Media>()
    for (const m of this.db.items) byId.set(m.id, m)
    for (const m of this.episodes) if (m.variants) byId.set(m.id, m)
    return byId
  })
  #owner = $derived.by(() => {
    const owner = new Map<number, Series>()
    for (const s of this.series) {
      for (const m of s.items) {
        if (m.variants) for (const v of m.variants) owner.set(v.id, s)
        else owner.set(m.id, s)
      }
    }
    return owner
  })
  #passed = $derived(
    new Set(
      this.series.flatMap((s) => passed(s.items).flatMap((m) => m.variants ?? m)).map((m) => m.id),
    ),
  )
  #totals = $derived(new Map(this.db.seasons.map((s) => [slug(s.title) + '/' + s.season, s.total])))
  #covers = $derived(new Map(this.db.series.map((s) => [slug(s.title), s.cover])))

  find = (id: number) => this.#byId.get(id)
  passed = (m: Media) => this.#passed.has(m.id)
  /** Whether the user has started this episode or a later one, so it no longer needs hiding. */
  reached = (m: Media) => started(m) || this.passed(m)
  ownerOf = (m: Media) => this.#owner.get(m.id)
  sameEpisode = (m: Media) => this.ownerOf(m)?.items.find((e) => sameEpisode(e, m))
  totalOf = (title: string, season: number) => this.#totals.get(slug(title) + '/' + season) ?? 0
  seasonEnd = (m: Media) => this.totalOf(m.title, m.season) || artwork.of(m)?.episodes || 0
  coverOf = (title: string) => this.#covers.get(slug(title)) ?? undefined
  choiceOf = (m: Media): Choice =>
    m.choice ?? (preferences.saved.remember ? this.db.choices[m.title] : undefined) ?? {}

  toggleSample() {
    this.sample = !this.sample
    this.demo = this.sample ? example() : empty
  }

  patch(id: number, changes: Partial<Media>) {
    const swap = (s: Snapshot) => ({
      ...s,
      items: s.items.map((m) => (m.id === id ? { ...m, ...changes } : m)),
    })
    if (id < 0) this.demo = swap(this.demo)
    else this.own = swap(this.own)
  }
  receive(data: Snapshot) {
    this.own = mergeCatalog(this.own, data) ?? this.own
    this.sample = false
    if (data.warnings?.length) notices.show(data.warnings.join(' '))
  }
  async reload() {
    const update = await invoke<Snapshot>('library', { since: this.own.revision })
    await this.apply(update)
  }
  private async apply(update: Snapshot) {
    const merged = mergeCatalog(this.own, update)
    if (merged) this.own = merged
    else {
      const full = await invoke<Snapshot>('library')
      this.own = mergeCatalog(this.own, full) ?? this.own
    }
  }

  async run(label: string, command: string, args: Record<string, unknown>) {
    if (notices.busy) return null
    notices.busy = label
    try {
      const result = await invoke<Snapshot | null>(command, { ...args, since: this.own.revision })
      if (!result) return null
      await this.apply(result)
      this.sample = false
      if (result.warnings?.length) notices.show(result.warnings.join(' '))
      return { ...this.own, opened: result.opened, warnings: result.warnings }
    } catch (e) {
      notices.fail(e)
      return null
    } finally {
      notices.busy = ''
    }
  }
}
export const library = new Library()
