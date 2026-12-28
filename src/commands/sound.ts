import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { t } from '../lib/i18n'
import type { Marked, Media } from '../lib/types'
import { library } from '../state/library.svelte'
import { notices } from '../state/notices.svelte'
import { inspect } from './episodes'

/** Each version can have different intro and credit timings. */
export const filesOf = (episodes: Media[]) =>
  episodes.flatMap((m) => m.variants ?? [m]).filter((m) => !library.unavailable(m))

export async function savedMarks(episodes: Media[]) {
  const ids = episodes.map((e) => e.id)
  const saved = await invoke<Marked[]>('saved_marks', { ids })
  return saved.length ? new Map(saved.map((entry) => [entry.id, entry])) : undefined
}

export async function findMarks(
  episodes: Media[],
  again: boolean,
  progress: (done: number, total: number) => void,
) {
  const ids = filesOf(episodes).map((m) => m.id)
  let unlisten: (() => void) | undefined
  try {
    unlisten = await listen<[number, number]>('listening', (e) => progress(...e.payload))
    const found = await invoke<Marked[]>('find_marks', { ids, again })
    return found.length ? new Map(found.map((f) => [f.id, f])) : undefined
  } catch (e) {
    notices.fail(e)
  } finally {
    unlisten?.()
  }
}
export const stopListening = () => invoke('stop_listening')

/** Duration tolerance in seconds before comparing audio across versions. */
const SAME = 1.5

export async function otherVersion(
  m: Media,
): Promise<{ at: number; apart: number; sure: boolean } | undefined> {
  const shown = library.sameEpisode(m)
  if (!shown?.variants || shown.watched || shown.position <= 0) return
  const last = shown.variants.reduce((a, b) => (b.played > a.played ? b : a))
  if (last.id === m.id) return
  const at = shown.position
  for (const v of [last, m]) if (!v.duration) await inspect(v)
  const [from, to] = [last, m].map((v) => library.find(v.id)?.duration ?? 0)
  const apart = to - from
  if (!from || !to || Math.abs(apart) < SAME) return { at, apart: 0, sure: true }
  if (!library.unavailable(last)) {
    notices.busy = t('notices.sameMoment')
    const found = await invoke<number | null>('same_moment', { from: last.id, to: m.id, at }).catch(
      () => null,
    )
    if (found !== null) return { at: found, apart, sure: true }
  }
  return { at: Math.min(at, to), apart, sure: false }
}
