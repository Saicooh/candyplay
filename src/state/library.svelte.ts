import { invoke } from '@tauri-apps/api/core'
import { example } from '../lib/example'
import { group, indexFiles } from '../lib/series'
import { indexTitles } from '../lib/titles'
import type { Choice, Media, Series, Snapshot } from '../lib/types'
import { notices } from './notices.svelte'
import { preferences } from './preferences.svelte'
import type { Tab } from './router.svelte'
const empty: Snapshot = { items: [], folders: [], choices: {}, series: [], seasons: [] }
const slug = (title: string) => title.toLocaleLowerCase()
/**
 * Biblioteca del usuario o la de ejemplo.
 * Cada cambio llega como una copia completa, así que no hace falta vigilar cada campo.
 */
class Library {
  own = $state.raw(empty)
  demo = $state.raw(empty)
  sample = $state(false)
  /** Cambia al buscar episodios, por si hay portadas nuevas junto a los archivos. */
  scans = $state(Date.now())
  db = $derived(this.sample ? this.demo : this.own)
  #offline = $derived(new Set(this.db.folders.filter((f) => !f.online).map((f) => f.id)))
  offline = (m: Media) => m.folder !== null && this.#offline.has(m.folder)
  unavailable = (m: Media) => m.missing || this.offline(m)

  series = $derived(group(this.db.items, this.db.series, (m) => !this.unavailable(m)))
  titles = $derived(indexTitles(this.series))
  /** Secciones de la biblioteca. «Pausadas» aparece cuando hay alguna. */
  filters = $derived<Tab[]>([
    'all',
    'watching',
    'pending',
    ...(this.series.some((s) => s.status === 'paused') ? (['paused'] as const) : []),
    'finished',
  ])
  /** Una entrada por episodio, más los archivos que no se han identificado. */
  episodes = $derived.by(() => {
    const items: Media[] = []
    for (const s of this.series) for (const m of s.items) items.push(m)
    for (const m of this.db.items) if (m.unsure) items.push(m)
    return items
  })
  paths = $derived(indexFiles(this.episodes, this.series))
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
  #totals = $derived(new Map(this.db.seasons.map((s) => [slug(s.title) + '/' + s.season, s.total])))
  #covers = $derived(new Map(this.db.series.map((s) => [slug(s.title), s.cover])))

  find = (id: number) => this.#byId.get(id)
  ownerOf = (m: Media) => this.#owner.get(m.id)
  /** La fila en la que aparece un archivo, junto a sus otras versiones. */
  sameEpisode = (m: Media) =>
    this.ownerOf(m)?.items.find((e) => e.season === m.season && e.episode === m.episode)
  /** Episodios que tiene la temporada completa, si se ha indicado. */
  totalOf = (title: string, season: number) => this.#totals.get(slug(title) + '/' + season) ?? 0
  /** Portada elegida a mano. */
  coverOf = (title: string) => this.#covers.get(slug(title)) ?? undefined
  /** Lo elegido para el episodio va antes que lo elegido para la serie. */
  choiceOf = (m: Media): Choice =>
    m.choice ?? (preferences.saved.remember ? this.db.choices[m.title] : undefined) ?? {}

  toggleSample() {
    this.sample = !this.sample
    this.demo = this.sample ? example() : empty
  }
  /** Sustituye un episodio sin tocar los demás. */
  patch(id: number, changes: Partial<Media>) {
    const swap = (s: Snapshot) => ({
      ...s,
      items: s.items.map((m) => (m.id === id ? { ...m, ...changes } : m)),
    })
    if (id < 0) this.demo = swap(this.demo)
    else this.own = swap(this.own)
  }
  receive(data: Snapshot) {
    this.own = data
    this.sample = false
    if (data.warnings?.length) notices.show(data.warnings.join(' '))
  }
  async reload() {
    this.own = await invoke<Snapshot>('library')
  }
  /** Ejecuta una orden que devuelve la biblioteca actualizada, o nada si se canceló. */
  async run(label: string, command: string, args: Record<string, unknown>) {
    if (notices.busy) return null
    notices.busy = label
    try {
      const result = await invoke<Snapshot | null>(command, args)
      if (result) this.receive(result)
      return result
    } catch (e) {
      notices.fail(e)
      return null
    } finally {
      notices.busy = ''
    }
  }
}
export const library = new Library()
