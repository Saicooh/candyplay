import { identity } from './artwork.ts'
import type { Media } from './types.ts'

export const labels = ['main', 'mixed', 'filler', 'recap'] as const
export type Tag = (typeof labels)[number]
export type Tags = Partial<Record<number, Tag>>
type Page = { at: number; tags: Tags; version?: number }
/** A partial guide is missing AnimeFillerList, which decides what counts as filler. */
export type Guide = { tags: Tags; partial?: boolean }
type Request = (id: number, offset: number) => Promise<Guide>
type Cache = Pick<Storage, 'getItem' | 'setItem'>
const hour = 3600000
const week = 168 * hour
const key = 'episodeGuide'
const version = 2 // Older pages omitted confirmed canon episodes.

/** Mixed episodes belong in the main filter and play during autoplay. */
export const isExtra = (tag?: Tag) => tag === 'filler' || tag === 'recap'

/** Count the files grouped into episodes, including mixed and unclassified episodes. */
export function mainRemaining(items: Media[], tags: Tags) {
  return items.reduce((n, m) => n + Number(!m.watched && !isExtra(tags[m.episode])), 0)
}

// User choices live separately from the expiring guide. All editions of an episode share one choice.
export function readLabels(text: string | null) {
  const result = new Map<string, Tags>()
  try {
    for (const [key, tags] of JSON.parse(text || '[]')) {
      if (typeof key !== 'string' || !tags || typeof tags !== 'object') continue
      const valid: Tags = {}
      for (const [n, value] of Object.entries(tags)) {
        if (/^[1-9]\d*$/.test(n) && labels.includes(value as Tag)) valid[Number(n)] = value as Tag
      }
      if (Object.keys(valid).length) result.set(key, valid)
    }
  } catch {
    // Ignore malformed preferences without affecting the guide.
  }
  return result
}

export function setLabel(choices: Map<string, Tags>, key: string, episode: number, tag?: Tag) {
  const next = new Map(choices)
  const tags = { ...next.get(key) }
  if (tag) tags[episode] = tag
  else delete tags[episode]
  if (Object.keys(tags).length) next.set(key, tags)
  else next.delete(key)
  return next
}

// An edit can move several episodes at once. Read all their original labels before
// writing the new numbers, including when one episode takes another's old number.
export function moveLabels(choices: Map<string, Tags>, before: Media[], after: Media[]) {
  if (!choices.size) return choices
  const previous = new Map(before.map((m) => [m.id, m]))
  const moves: { key: string; n: number; tag: Tag }[] = []
  const retained: { key: string; n: number; tag: Tag }[] = []
  const next = new Map([...choices].map(([key, tags]) => [key, { ...tags }]))
  for (const m of after) {
    const old = previous.get(m.id)
    if (!old || old.unsure || m.unsure || !m.season) continue
    const from = identity(old)
    const tag = choices.get(from)?.[old.episode]
    if (!tag) continue
    const key = identity(m)
    if (from === key && old.episode === m.episode) {
      retained.push({ key, n: m.episode, tag })
      continue
    }
    delete next.get(from)![old.episode]
    moves.push({ key, n: m.episode, tag })
  }
  if (!moves.length) return choices
  // Existing choices at the destination take priority when two series are merged.
  for (const { key, n, tag } of [...retained, ...moves]) {
    const tags = next.get(key) ?? {}
    tags[n] ??= tag
    next.set(key, tags)
  }
  for (const [key, tags] of next) if (!Object.keys(tags).length) next.delete(key)
  return next
}

export type Shown = 'all' | 'main' | 'extras'
export const pick = (episodes: Media[], tags: Tags, shown: Shown) =>
  shown === 'all' ? episodes : episodes.filter((m) => isExtra(tags[m.episode]) === (shown === 'extras'))

// MAL serves 100 rows at a time. Don't request every previous page for a partial library.
export const offsetOf = (episode: number) => Math.floor((episode - 1) / 100) * 100
export function pagesFor(episodes: Media[], current: number) {
  const pages = new Set([offsetOf(current)])
  for (const m of episodes) pages.add(offsetOf(m.episode))
  return [...pages].filter((offset) => offset >= 0 && offset < 100000)
}

export class EpisodeGuide {
  private pages = new Map<string, Page>()
  private pending = new Map<string, Promise<Tags>>()
  private request: Request
  private storage: Cache

  private changed?: () => void
  constructor(request: Request, storage: Cache = localStorage, changed?: () => void) {
    this.request = request
    this.changed = changed
    this.storage = storage
    try {
      for (const [id, page] of JSON.parse(storage.getItem(key) ?? '[]')) {
        if (
          Number.isFinite(page.at) &&
          page.tags &&
          Object.values(page.tags).every((v) => labels.includes(v as Tag))
        )
          this.pages.set(id, page)
      }
    } catch {
      // The cache is optional.
    }
  }

  cached(id: number, offset: number) {
    return this.pages.get(id + '/' + offset)?.tags
  }

  // Render cached pages first, then refresh one page at a time while the season is open.
  watch(id: number, pages: number[], show: (tags: Tags) => void) {
    let cancelled = false
    const loaded = new Map(pages.map((offset) => [offset, this.cached(id, offset)]))
    const update = () => show(Object.assign({}, ...loaded.values()))
    update()
    const refresh = async () => {
      for (const offset of pages) {
        const tags = await this.load(id, offset)
        if (cancelled) return
        if (tags !== loaded.get(offset)) {
          loaded.set(offset, tags)
          update()
        }
      }
    }
    // Offline or rate limited: stop the queue and keep the last good labels.
    void refresh().catch(() => {})
    return () => {
      cancelled = true
    }
  }

  async load(id: number, offset: number) {
    const page = id + '/' + offset
    const previous = this.pages.get(page)
    if (previous?.version === version && Date.now() - previous.at < week) return previous.tags
    const active = this.pending.get(page)
    if (active) return active
    const task = this.request(id, offset)
      .then(({ tags, partial }) => {
        // Keep the complete labels from last week and try again in an hour.
        if (partial && previous) tags = previous.tags
        this.pages.delete(page)
        this.pages.set(page, { version, at: Date.now() - (partial ? week - hour : 0), tags })
        if (this.pages.size > 200) this.pages.delete(this.pages.keys().next().value!)
        this.changed?.()
        try {
          this.storage.setItem(key, JSON.stringify([...this.pages]))
        } catch {
          // Still usable for this session when storage is full.
        }
        return tags
      })
      .finally(() => this.pending.delete(page))
    this.pending.set(page, task)
    return task
  }
}

// Only bypass consecutive, available episodes with explicit badges. Never jump over
// a missing file, an interrupted episode or the end of a season.
export function afterExtras(
  items: Media[],
  current: Media,
  tag: (n: number) => Tag | undefined,
  usable: (m: Media) => boolean,
) {
  let expected = current.episode + 1
  for (const m of items) {
    if (m.season !== current.season || m.episode < expected) continue
    if (m.episode !== expected || !usable(m)) break
    if (!isExtra(tag(expected)) || ((m.position || m.played) && !m.watched)) return m
    expected++
  }
  return undefined
}
