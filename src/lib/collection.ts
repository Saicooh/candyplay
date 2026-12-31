import { started } from './series.ts'
import type { Media, Series } from './types.ts'

type Missing = { item: Media; from: number; to: number; reason: 'gap' | 'lost' | 'offline' }
/** Only infer holes inside a known season or up to a confirmed final episode.
 * Some seasons start at a continuing number (e.g. S2E13). */
export function missingEpisodes(
  series: Series[],
  offline: (m: Media) => boolean,
  end: (m: Media) => number,
  includeEarlier = false,
) {
  const output: Missing[] = []
  for (const s of series) {
    // Series items are in episode order. Rewatching an older episode doesn't reset progress.
    let reached = includeEarlier ? -1 : s.items.length - 1
    while (reached >= 0 && (!s.items[reached].season || !started(s.items[reached]))) reached--
    let previous: Media | undefined
    const finish = () => {
      if (!previous) return
      const total = end(previous)
      if (total > previous.episode)
        output.push({ item: previous, from: previous.episode + 1, to: total, reason: 'gap' })
    }
    for (let i = Math.max(0, reached); i < s.items.length; i++) {
      const item = s.items[i]
      if (!item.season) continue
      const start =
        previous?.season === item.season
          ? previous.episode + 1
          : item.season > 1 && previous && item.episode === previous.episode + 1
            ? item.episode
            : 1
      if (previous?.season !== item.season) finish()
      if (i !== reached && item.episode > start)
        output.push({ item, from: start, to: item.episode - 1, reason: 'gap' })
      if (i === reached && item.watched) {
        previous = item
        continue
      }
      if (offline(item)) {
        const last = output.at(-1)
        if (
          last?.reason === 'offline' &&
          last.item === previous &&
          previous?.season === item.season &&
          previous.folder === item.folder &&
          last.to + 1 === item.episode
        ) {
          last.to = item.episode
          last.item = item
        } else output.push({ item, from: item.episode, to: item.episode, reason: 'offline' })
      } else if (item.missing)
        output.push({ item, from: item.episode, to: item.episode, reason: 'lost' })
      previous = item
    }
    finish()
  }
  return output
}

/** One scan per folder and season. A moved file always needs its own picker. */
export function groupMissing(rows: Missing[]) {
  type Block = Pick<Missing, 'item' | 'reason'> & { ranges: Missing[]; count: number }
  const seasons: { title: string; season: number; blocks: Block[] }[] = []
  const folders = new Map<string, Block>()
  // missingEpisodes emits consecutive rows for each season.
  for (const row of rows) {
    const { item, reason } = row
    let group = seasons.at(-1)
    if (!group || group.title !== item.title || group.season !== item.season) {
      group = { title: item.title, season: item.season, blocks: [] }
      seasons.push(group)
      folders.clear()
    }
    const key = reason + '/' + item.folder
    let block = folders.get(key)
    if (!block) {
      block = { item, reason, ranges: [], count: 0 }
      group.blocks.push(block)
      if (reason !== 'lost') folders.set(key, block)
    }
    block.ranges.push(row)
    block.count += row.to - row.from + 1
  }
  return seasons
}

type Reference = Pick<Media, 'episodeId' | 'id' | 'path'>
export type Playlist = { name: string; files: Reference[] }
export function rememberQueue(name: string, items: Media[]): Playlist {
  return { name: name.trim(), files: items.map(({ episodeId, id, path }) => ({ episodeId, id, path })) }
}

export function readPlaylists(text: string | null): Playlist[] {
  try {
    const lists = JSON.parse(text ?? '[]')
    if (!Array.isArray(lists)) return []
    const names = new Set<string>()
    return lists.filter((l) => {
      if (typeof l?.name !== 'string' || !l.name.trim() || !Array.isArray(l.files) || !l.files.length)
        return false
      const key = l.name.trim().toLowerCase()
      if (
        names.has(key) ||
        !l.files.every(
          (f: Reference) => typeof f?.path === 'string' && !!f.path && Number.isSafeInteger(f.id),
        )
      )
        return false
      names.add(key)
      return true
    })
  } catch {
    return []
  }
}
export function recoverQueue(
  list: Playlist,
  items: Media[],
  unavailable: (m: Media) => boolean = (m) => m.missing,
) {
  const paths = new Map(items.map((m) => [m.path.toLowerCase(), m]))
  const ids = new Map(items.map((m) => [m.id, m]))
  const found = new Set<number>()
  for (const file of list.files) {
    const candidate = ids.get(file.id)
    const item =
      paths.get(file.path.toLowerCase()) ??
      (file.episodeId != null && candidate?.episodeId === file.episodeId ? candidate : undefined)
    if (item && !unavailable(item)) found.add(item.id)
  }
  return { ids: [...found], missing: list.files.length - found.size }
}
