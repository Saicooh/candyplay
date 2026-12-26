import type { Media } from '../lib/types'
import { library } from './library.svelte'
/** Episodios que se verán a continuación. Solo dura mientras Candyplay está abierto. */
class Queue {
  ids = $state.raw<number[]>(JSON.parse(sessionStorage.getItem('queue') ?? '[]'))
  items = $derived(this.ids.map(library.find).filter((m): m is Media => !!m))
  has = (m: Media) => this.ids.includes(m.id)
  add(m: Media) {
    if (!this.has(m)) this.ids = [...this.ids, m.id]
  }
  remove(id: number) {
    this.ids = this.ids.filter((i) => i !== id)
  }
  move(from: number, step: number) {
    const ids = this.items.map((m) => m.id)
    const [id] = ids.splice(from, 1)
    ids.splice(from + step, 0, id)
    this.ids = ids
  }
  clear = () => {
    this.ids = []
  }
}
export const queue = new Queue()
