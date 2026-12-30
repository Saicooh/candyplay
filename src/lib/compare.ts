import { seasonIds } from './activity.ts'
import type { Anime } from './artwork.ts'
import type { Entry, Provider } from './lists.ts'
import { differentRun, planMerge, type ListChange } from './merge.ts'
import type { Media, Series } from './types.ts'

export type Source = Provider | 'local'
export const sources: Source[] = ['local', 'mal', 'anilist']
type Progress = ListChange['after']
type Local = {
  title: string
  season: number
  items: Media[]
  anilist: number
  mal?: number | null
  total?: number | null
}
export type Comparison = {
  title: string
  local?: Local
  ids: Partial<Record<Provider, number>>
  values: Partial<Record<Source, Progress>>
  source: Source
  selected: boolean
  limits: Partial<Record<Provider, number | null>>
}

export function seasons(series: Series[], info: (m: Media) => Anime | null | undefined) {
  const rows: Local[] = []
  for (const s of series) {
    const groups = new Map<number, Media[]>()
    for (const m of s.items) {
      if (m.id < 1 || !m.season || m.unsure) continue
      if (!groups.has(m.season)) groups.set(m.season, [])
      groups.get(m.season)!.push(m)
    }
    for (const [season, items] of groups) {
      const meta = info(items[0])
      const { anilist, mal } = seasonIds(meta)
      if (anilist) rows.push({ title: s.title, season, items, anilist, mal, total: meta?.episodes })
    }
  }
  return rows
}

function localProgress(local: Local): Progress {
  let progress = 0
  let expected = 1
  // A lone watched file at the end of a season is not proof of earlier progress.
  for (const item of local.items) {
    if (item.episode !== expected++ || (!item.watched && !item.omitted)) break
    // Bridge an omitted extra only when a later episode has actually been watched.
    if (item.watched) progress = item.episode
  }
  return { progress, status: !progress ? 'pending' : progress === local.total ? 'finished' : 'watching' }
}

// A rescan, a new match or playback can invalidate the preview while the dialog is open.
export function localMatches(row: Comparison, current: Local[]) {
  const { local, values } = row
  if (!local) return true
  const matches = current.filter(
    (s) => s.anilist === local.anilist || (local.mal && s.mal === local.mal),
  )
  if (matches.length !== 1) return false
  const [live] = matches
  return (
    live.title === local.title &&
    live.season === local.season &&
    live.anilist === local.anilist &&
    live.mal === local.mal &&
    live.total === local.total &&
    live.items.length === local.items.length &&
    live.items.every(
      (m, i) =>
        m.id === local.items[i].id &&
        m.episode === local.items[i].episode &&
        m.omitted === local.items[i].omitted,
    ) &&
    localProgress(live).progress === values.local?.progress
  )
}

/** What a row would change, leaving out the places in `skip`. */
export function changesFor(row: Comparison, skip: Source[] = []) {
  const after = row.values[row.source]!
  const remote: ListChange[] = []
  for (const provider of ['mal', 'anilist'] as const) {
    const mediaId = row.ids[provider]
    const before = row.values[provider] ?? null
    if (
      skip.includes(provider) ||
      !mediaId ||
      provider === row.source ||
      (before ? differentRun(before, after) : after.status === 'rewatching') ||
      (before?.progress === after.progress && (row.source === 'local' || before.status === after.status))
    )
      continue
    const limit = row.limits[provider]
    if (limit && (after.progress > limit || (after.status === 'finished' && after.progress !== limit)))
      continue
    remote.push({ title: row.title, provider, mediaId, before, after })
  }
  const incoming =
    skip.includes('local') || row.source === 'local' || after.status === 'rewatching'
      ? []
      : (row.local?.items.filter(
          (m) =>
            !m.watched &&
            !m.omitted &&
            m.episode <= after.progress &&
            !m.position &&
            !m.played &&
            !m.variants?.some((v) => (v.position || v.played) && !v.watched),
        ) ?? [])
  return { remote, incoming, lower: remote.some((r) => r.before && r.before.progress > after.progress) }
}

/** Safe to suggest: some progress goes up. Adding unwatched files to a list, or choosing between
 * two statuses, is left to the user. */
export function advances(row: Comparison) {
  const { remote, incoming, lower } = changesFor(row)
  return (
    !lower && (!!incoming.length || remote.some((r) => r.after.progress > (r.before?.progress ?? 0)))
  )
}

export async function compareLists(
  local: Local[],
  mal: Entry[] | null,
  anilist: Entry[] | null,
  lookup: Parameters<typeof planMerge>[2],
) {
  const skipped: string[] = []
  const rows: Comparison[] = []
  const byMal = new Map(mal?.map((m) => [m.id, m]))
  const byAni = new Map(anilist?.map((m) => [m.id, m]))
  const seen = new Set<string>()
  const ambiguous = new Set<string>()
  const aniByMal = new Map<number, number>()
  for (const a of byAni.values()) {
    if (!a.malId) continue
    if (aniByMal.has(a.malId)) ambiguous.add('m' + a.malId)
    aniByMal.set(a.malId, a.id)
  }
  for (const l of local) {
    for (const key of ['a' + l.anilist, ...(l.mal ? ['m' + l.mal] : [])]) {
      if (seen.has(key)) ambiguous.add(key)
      seen.add(key)
    }
  }
  function add(title: string, ids: Comparison['ids'], m?: Entry, a?: Entry, l?: Local) {
    const values: Comparison['values'] = {}
    if (m) values.mal = { progress: m.progress, status: m.status }
    if (a) values.anilist = { progress: a.progress, status: a.status }
    if (l) values.local = localProgress(l)
    const choices = sources.filter((s) => values[s])
    if (!choices.length) return
    const source = choices.reduce(
      (best, s) => (values[s]!.progress > values[best]!.progress ? s : best),
      a ? 'anilist' : m ? 'mal' : 'local',
    )
    const row: Comparison = {
      title,
      ids,
      local: l,
      values,
      source,
      limits: { mal: m?.total ?? l?.total, anilist: a?.total ?? l?.total },
      selected: false,
    }
    row.selected = advances(row)
    if (
      choices.some((s) => {
        const changes = changesFor({ ...row, source: s })
        return changes.remote.length || changes.incoming.length
      })
    )
      rows.push(row)
  }
  for (const l of local) {
    const a = byAni.get(l.anilist)
    const m = l.mal ? byMal.get(l.mal) : undefined
    if (
      ambiguous.has('a' + l.anilist) ||
      ambiguous.has('m' + l.mal) ||
      (a && a.malId !== (l.mal ?? null)) ||
      ((m?.status === 'rewatching' || a?.status === 'rewatching') &&
        !(m?.status === 'rewatching' && a?.status === 'rewatching')) ||
      (l.mal && aniByMal.has(l.mal) && aniByMal.get(l.mal) !== l.anilist) ||
      (l.total && l.items.some((e) => e.episode > l.total!))
    ) {
      skipped.push(l.title)
      continue
    }
    if (a) byAni.delete(a.id)
    if (m) byMal.delete(m.id)
    // Local history has no notion of a second run. Compare two rewatches only with each other.
    add(
      l.title,
      { mal: (mal && l.mal) || undefined, anilist: anilist ? l.anilist : undefined },
      m,
      a,
      m?.status === 'rewatching' ? undefined : l,
    )
  }
  if (mal && anilist) {
    // An ambiguous local match must not reappear as an apparently safe two-account row.
    for (const [id, a] of byAni) if (seen.has('a' + id) || seen.has('m' + a.malId)) byAni.delete(id)
    for (const id of byMal.keys()) if (seen.has('m' + id)) byMal.delete(id)
    const resolved = new Map<number, number>()
    const plan = await planMerge([...byMal.values()], [...byAni.values()], async (ids, page) => {
      const result = await lookup(ids, page)
      for (const item of result.media)
        if (typeof item.id === 'number' && item.idMal) resolved.set(item.id, item.idMal)
      return result
    })
    skipped.push(...plan.skipped)
    const matches = new Map([...byAni.values()].map((a) => [a.malId, a]))
    for (const change of plan.changes) {
      const m =
        change.provider === 'mal'
          ? byMal.get(change.mediaId)
          : byMal.get(byAni.get(change.mediaId)?.malId ?? resolved.get(change.mediaId) ?? 0)
      const a = change.provider === 'anilist' ? byAni.get(change.mediaId) : matches.get(change.mediaId)
      // Only MAL-only rows need a lookup. Keep their resolved AniList ID with the row.
      if ((!a && !m) || (change.provider === 'anilist' && !a && seen.has('a' + change.mediaId))) {
        skipped.push(change.title)
        continue
      }
      add(change.title, { mal: m?.id ?? a?.malId ?? undefined, anilist: a?.id ?? change.mediaId }, m, a)
    }
    for (const m of byMal.values()) {
      const a = matches.get(m.id)
      if (
        a &&
        a.progress === m.progress &&
        a.status !== m.status &&
        !differentRun(a, m) &&
        !ambiguous.has('m' + m.id)
      )
        add(m.title, { mal: m.id, anilist: a.id }, m, a)
    }
  }
  return { rows, skipped }
}
