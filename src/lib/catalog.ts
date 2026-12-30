import type { Media, Snapshot } from './types.ts'

/** A delta contains the final state of each touched id, even after delete + reuse. */
export function mergeCatalog(current: Snapshot, update: Snapshot): Snapshot | undefined {
  if (
    current.revision !== undefined &&
    update.revision !== undefined &&
    update.revision < current.revision
  )
    return current
  if (update.base == null) return update
  // An overlapping response includes every edit since its base. A gap needs a fresh snapshot.
  if (current.revision === undefined || update.base > current.revision) return

  let items = current.items
  if (update.items.length || update.removed?.length) {
    const removed = new Set(update.removed)
    const changed = update.items
    // Both lists come from SQLite ordered by file id. Keep untouched objects by reference.
    const result: Media[] = []
    let i = 0
    for (const old of items) {
      while (i < changed.length && changed[i].id < old.id) result.push(changed[i++])
      if (changed[i]?.id === old.id) result.push(changed[i++])
      else if (!removed.has(old.id)) result.push(old)
    }
    while (i < changed.length) result.push(changed[i++])
    items = result
  }
  const { folders, seasons, series, choices } = update.metadata ? update : current
  return { revision: update.revision, items, folders, seasons, series, choices }
}
