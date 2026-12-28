import { SvelteMap } from 'svelte/reactivity'
import { demoInfo } from '../lib/example'
import type { Info, Media } from '../lib/types'

class Files {
  reading = $state(0)
  #known = new SvelteMap<number, Info | null>()
  of = (m: Media) => (m.id < 0 ? demoInfo : (this.#known.get(m.id) ?? undefined))
  /** A cached null counts as a probe attempt. */
  asked = (m: Media) => m.id < 0 || this.#known.has(m.id)
  store = (id: number, info: Info | null) => this.#known.set(id, info)
  forget = (id: number) => this.#known.delete(id)
}
export const files = new Files()
