import { invoke } from '@tauri-apps/api/core'
import { readLocal, type Collection, type Route } from '../lib/shelves'
import { library } from '../state/library.svelte'
import { native } from '../state/native'

/** The example library and the browser preview never touch the real one. */
const local = () => library.sample || !native
const lists = () => (library.sample ? 'sampleCollections' : 'collections')
const orders = (origin: string) => (library.sample ? 'demoOrder:' : 'order:') + origin

// Quick changes must reach the library in the order they were made.
let last: Promise<unknown> = Promise.resolve()
function write(key: string, value: unknown, command: string, args: Record<string, unknown>) {
  const next = last.then(async () => {
    if (local()) localStorage.setItem(key, JSON.stringify(value))
    else await invoke(command, args)
  })
  last = next.catch(() => {})
  return next
}

export async function readCollections() {
  await last
  if (!local()) return invoke<Collection[]>('collections')
  return readLocal<Collection[]>(
    lists(),
    [],
    (xs) =>
      Array.isArray(xs) && xs.every((x) => typeof x?.name === 'string' && Array.isArray(x.selected)),
  )
}
export const saveCollections = (list: Collection[]) => write(lists(), list, 'save_collections', { list })

export async function readRoute(origin: string): Promise<Route> {
  await last
  const empty: Route = { added: [], omitted: [], order: [], remote: [], chronology: [], mode: 'air' }
  if (!local()) return (await invoke<Route | null>('watch_order', { origin })) ?? empty
  return readLocal<Route>(orders(origin), empty, (x) =>
    [x.added, x.omitted, x.order, x.remote, x.chronology].every(Array.isArray),
  )
}
export const saveRoute = (origin: string, order: Route) =>
  write(orders(origin), order, 'save_watch_order', { origin, order })
