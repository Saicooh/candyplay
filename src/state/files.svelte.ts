import { SvelteMap } from 'svelte/reactivity'
import { demoInfo } from '../lib/example'
import type { Info, Media } from '../lib/types'
/**
 * Pistas y resolución de cada archivo. Se piden al abrir una ficha y no viajan con la biblioteca,
 * porque ocupan más que todo lo demás junto.
 */
class Files {
  /** Episodio cuyas pistas se están leyendo. */
  reading = $state(0)
  #known = new SvelteMap<number, Info | null>()
  of = (m: Media) => (m.id < 0 ? demoInfo : (this.#known.get(m.id) ?? undefined))
  /** Ya se intentó leer, aunque no se pudiera. */
  asked = (m: Media) => m.id < 0 || this.#known.has(m.id)
  store = (id: number, info: Info | null) => this.#known.set(id, info)
  forget = (id: number) => this.#known.delete(id)
}
export const files = new Files()
