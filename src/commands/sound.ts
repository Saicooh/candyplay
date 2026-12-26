import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { t } from '../lib/i18n'
import type { Marked, Media } from '../lib/types'
import { library } from '../state/library.svelte'
import { notices } from '../state/notices.svelte'
import { inspect } from './episodes'

/** Los archivos de unos episodios. Cada versión tiene sus propios tiempos. */
export const filesOf = (episodes: Media[]) =>
  episodes.flatMap((m) => m.variants ?? [m]).filter((m) => !library.unavailable(m))
/** Busca la introducción y los créditos comparando el sonido. Devuelve nada si se canceló. */
export async function findMarks(
  episodes: Media[],
  again: boolean,
  progress: (done: number, total: number) => void,
) {
  const ids = filesOf(episodes).map((m) => m.id)
  const heard = await listen<[number, number]>('listening', (e) => progress(...e.payload))
  try {
    const found = await invoke<Marked[]>('find_marks', { ids, again })
    return found.length ? new Map(found.map((f) => [f.id, f])) : undefined
  } catch (e) {
    notices.fail(e)
  } finally {
    heard()
  }
}
export const stopListening = () => invoke('stop_listening')

/** Diferencia de duración que no cambia nada: unos fotogramas en negro al final. */
const SAME = 1.5
/** Punto por el que seguir en otra versión de un episodio, y si hace falta preguntarlo. */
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
