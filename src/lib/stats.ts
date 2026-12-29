import type { WatchState } from './activity.ts'
import { isGenre } from './artwork.ts'
import { maximum, type Entry } from './lists.ts'

export type Bar = { value: number; n: number }
type Listed = { entry: Entry }

/** Finished first, so the bar starts with what has been watched. */
export const order: WatchState[] = ['finished', 'rewatching', 'watching', 'paused', 'dropped', 'pending']
export const watchedMinutes = (e: Entry) => e.progress * (e.minutes ?? 0)

export function countStates(items: WatchState[]) {
  return order.map((status) => ({ status, n: items.filter((s) => s === status).length }))
}

export function summarize(entries: Entry[], scale: string) {
  const top = maximum(scale)
  const step = top === 100 ? 10 : 1
  const scores: Bar[] = Array.from({ length: top / step }, (_, i) => ({ value: (i + 1) * step, n: 0 }))
  const scored = entries.filter((e) => e.score > 0)
  for (const { score } of scored) {
    const at = Math.min(scores.length, Math.max(1, Math.round(score / step)))
    scores[at - 1].n++
  }

  const seen = entries.filter((e) => e.progress > 0)
  const byYear = new Map<number, number>()
  const byGenre = new Map<string, number>()
  for (const { year, genres } of seen) {
    if (year) byYear.set(year, (byYear.get(year) ?? 0) + 1)
    // MyAnimeList mixes genres with themes and demographics.
    for (const name of genres ?? []) if (isGenre(name)) byGenre.set(name, (byGenre.get(name) ?? 0) + 1)
  }
  const known = [...byYear.keys()].sort((a, b) => a - b)
  const years: Bar[] = known.length
    ? Array.from({ length: known.at(-1)! - known[0] + 1 }, (_, i) => ({
        value: known[0] + i,
        n: byYear.get(known[0] + i) ?? 0,
      }))
    : []

  return {
    episodes: entries.reduce((n, e) => n + e.progress, 0),
    minutes: entries.reduce((n, e) => n + watchedMinutes(e), 0),
    average: scored.length ? scored.reduce((n, e) => n + e.score, 0) / scored.length : 0,
    scores: scored.length ? scores : [],
    years,
    genres: [...byGenre].map(([name, n]) => ({ name, n })).sort((a, b) => b.n - a.n),
  }
}

/** Highest first, leaving out entries without a value. Ties keep the order of the list. */
export function ranked<T extends Listed>(items: T[], value: (e: Entry) => number) {
  return items.filter((i) => value(i.entry) > 0).sort((a, b) => value(b.entry) - value(a.entry))
}
