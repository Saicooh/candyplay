import { invoke } from '@tauri-apps/api/core'
import { example } from '../lib/example'
import { group } from '../lib/series'
import type { Choice, Media, Snapshot } from '../lib/types'
import { notices } from './notices.svelte'
import { preferences } from './preferences.svelte'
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
  /** Secciones de la biblioteca. «Pausadas» aparece cuando hay alguna. */
  filters = $derived([
    'Todas',
    'En curso',
    'Pendientes',
    ...(this.series.some((s) => s.status === 'Pausadas') ? ['Pausadas'] : []),
    'Terminadas',
  ])
  /** Una entrada por episodio, más los archivos que no se han identificado. */
  episodes = $derived([...this.series.flatMap((s) => s.items), ...this.db.items.filter((m) => m.unsure)])
  #byId = $derived(new Map([...this.db.items, ...this.episodes].map((m) => [m.id, m])))
  #owner = $derived(
    new Map(
      this.series.flatMap((s) =>
        s.items.flatMap((m) => (m.variants ?? [m]).map((v) => [v.id, s] as const)),
      ),
    ),
  )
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
