import { invoke } from '@tauri-apps/api/core'
import { plural } from '../lib/format'
import { dialogs } from '../state/dialogs.svelte'
import { library } from '../state/library.svelte'
import { notices } from '../state/notices.svelte'
import { preferences } from '../state/preferences.svelte'
import { router } from '../state/router.svelte'
import { apply, needsApp } from './episodes'
import { open } from './open'

/** Carpeta que se está añadiendo y lo que se ha encontrado en ella. */
export const adding = $state({ path: '', deep: true, found: '', note: '', error: '' })

export async function addFolder() {
  if (preferences.dirty) return router.ask(addFolder)
  dialogs.close()
  if (notices.busy || needsApp()) return
  try {
    const path = await invoke<string | null>('browse')
    if (!path) return
    Object.assign(adding, { path, deep: true, found: '', note: '', error: '' })
    dialogs.show('Añadir carpeta')
    examine()
  } catch (e) {
    notices.fail(e)
  }
}
export async function browse() {
  const path = await invoke<string | null>('browse').catch(() => null)
  if (path) {
    adding.path = path
    examine()
  }
}
export async function examine() {
  const { path, deep } = adding
  Object.assign(adding, { found: '', note: '', error: '' })
  const same = () => adding.path === path && adding.deep === deep
  try {
    type Found = { series: number; episodes: number; unsure: number }
    const r = await invoke<Found>('preview', { path, deep })
    if (!same()) return
    if (r.episodes + r.unsure === 0) adding.error = 'No hay vídeos compatibles en esta ubicación.'
    else {
      adding.found = r.episodes
        ? `${plural(r.series, 'serie')} · ${plural(r.episodes, 'episodio')}`
        : plural(r.unsure, 'vídeo')
      if (r.unsure)
        adding.note = r.episodes
          ? `${plural(r.unsure, 'archivo')} por identificar en Carpetas.`
          : 'Elige la serie y el episodio en Carpetas.'
    }
  } catch (e) {
    if (same()) adding.error = String(e)
  }
}
export function confirmFolder() {
  dialogs.close()
  open('Añadiendo carpeta…', 'add_folder', { path: adding.path, deep: adding.deep })
}
/** Las carpetas del ejemplo no existen, así que solo se avisa. */
const real = (work: () => void) =>
  library.sample ? notices.show('Las carpetas del ejemplo no existen en tu equipo.') : work()
export const refresh = (id: number) =>
  real(async () => {
    const result = await library.run('Buscando episodios…', 'refresh', { id })
    if (!result) return
    library.scans++
    if (!result.warnings?.length && result.folders.some((f) => f.id === id && f.online)) {
      notices.show('Carpeta actualizada')
    }
  })
export const relocate = (id: number) => real(() => apply(id, 'relocate'))
export function forget(id: number) {
  if (!library.sample) return apply(id, 'forget')
  dialogs.close()
  notices.show('Las carpetas del ejemplo son de solo lectura.')
}
