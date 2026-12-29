import { basename } from './format.ts'
import type { Media, Series } from './types.ts'

export type Placed = { id: number; season: number; episode: number }

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })
export const byName = (files: Media[]) =>
  [...files].sort((a, b) => collator.compare(basename(a.path), basename(b.path)))

export const inOrder = (files: Placed[], first: number) =>
  files.map((f, i) => ({ ...f, episode: first + i }))

/** Use the numbers in the filenames. If they repeat, the names had none, so follow their order. */
export function place(files: Media[]): Placed[] {
  const placed = byName(files).map(({ id, season, episode }) => ({ id, season, episode }))
  const numbers = new Set(placed.map((f) => f.season + '/' + f.episode))
  return numbers.size === placed.length ? placed : inOrder(placed, 1)
}

/** Files that will become another version of an episode the series or this selection already has. */
export function repeated(files: Placed[], series?: Series) {
  const taken = new Set(
    series?.items.filter((m) => !m.missing).map((m) => m.season + '/' + m.episode) ?? [],
  )
  const again = new Set<number>()
  for (const f of files) {
    const at = f.season + '/' + f.episode
    if (taken.has(at)) again.add(f.id)
    taken.add(at)
  }
  return again
}
