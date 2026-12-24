import { invoke } from '@tauri-apps/api/core'
import { place } from '../lib/format'
import { key } from '../lib/titles'
import type { Choice, Info, Media } from '../lib/types'
import { dialogs, menu } from '../state/dialogs.svelte'
import { artwork } from '../state/artwork.svelte'
import { files } from '../state/files.svelte'
import { library } from '../state/library.svelte'
import { native } from '../state/native'
import { notices } from '../state/notices.svelte'
import { router } from '../state/router.svelte'

export const needsApp = () => {
  if (!native) notices.show('Abre Candyplay.exe para usar tus vídeos.')
  return !native
}
type Change =
  | { action: 'watched' | 'reset' | 'unlist' | 'remove' }
  | { action: 'edit'; title: string; season: number; episode: number; following: boolean }
  | { action: 'link'; target: number }
  | { action: 'rename'; title: string }
  | { action: 'pause'; on: boolean }
  | { action: 'total'; season: number; total: number }
/** Ejecuta una orden sobre un episodio o su serie. Devuelve si se guardó. */
export async function apply(id: number, command: string, args: Record<string, unknown> = {}) {
  dialogs.close()
  menu.close()
  if (id < 0) {
    notices.show('Las series del ejemplo son de solo lectura.')
    return false
  }
  const done = !!(await library.run('Guardando…', command, { id, ...args }))
  const { active } = router
  if (done && !active) router.selected = ''
  else if (active && !active.items.some((i) => i.season === router.season)) {
    router.season = active.current.season
  }
  return done
}
export const change = (id: number, change: Change) => apply(id, 'change', { change })
/** Sigue a la serie cuando cambia de nombre o el episodio pasa a otra. */
function follow(title: string, season = router.season) {
  router.selected = library.series.find((s) => key(s.title) === key(title))?.title ?? ''
  router.season = season
}
/** Corrige la serie y el número sin tocar el archivo. */
export async function correct(
  m: Media,
  title: string,
  season: number,
  episode: number,
  following = false,
) {
  const open = !!router.selected
  if (!(await change(m.id, { action: 'edit', title, season, episode, following }))) return
  router.identifying = undefined
  if (open) follow(title, season)
  notices.show(`${title} · ${place({ ...m, season, episode })}${following ? ' y siguientes' : ''}`)
}
export function identify(m: Media, as?: Media) {
  dialogs.close()
  menu.close()
  router.identifying = { m, as }
  router.body.scrollTop = 0
  inspect(m)
}
/** Vincula un archivo con el episodio elegido en «Identificar archivo». */
export async function link(title: string, season: number, episode: number) {
  const { m, as } = router.identifying!
  // Un episodio que perdió su archivo recupera el enlace con todo su progreso.
  const lost = library.series
    .find((s) => key(s.title) === key(title))
    ?.items.find(
      (e) =>
        e.id !== m.id && e.season === season && e.episode === episode && (e.missing || e.id === as?.id),
    )
  if (!lost) return correct(m, title, season, episode)
  if (await change(m.id, { action: 'link', target: lost.id })) {
    files.forget(lost.id)
    router.identifying = undefined
    notices.show(`${title} · ${place(lost)}`)
  }
}
/** Elige otro archivo para un episodio que ya está en la biblioteca. */
export async function relink(m: Media) {
  if (await apply(m.id, 'locate')) files.forget(m.id)
}
export async function rename(m: Media, title: string) {
  const { selected, season } = router
  if (await change(m.id, { action: 'rename', title })) {
    artwork.rename(m.title, title)
    if (selected) follow(title, season)
  }
}
/** Lee una vez las pistas y la duración del archivo. La ficha funciona sin esta información. */
export async function inspect(m: Media) {
  if (!native || files.asked(m) || library.unavailable(m) || files.reading === m.id) return
  files.reading = m.id
  try {
    const found = await invoke<{ info: Info | null; duration: number }>('inspect', { id: m.id })
    files.store(m.id, found.info)
    if (found.duration !== m.duration) library.patch(m.id, { duration: found.duration })
  } catch {
    // El reproductor volverá a intentarlo.
    files.store(m.id, null)
  } finally {
    if (files.reading === m.id) files.reading = 0
  }
}
export function changeTracks(m: Media) {
  dialogs.show('Pistas de la serie', { m })
  inspect(m)
}
export async function applyTracks(m: Media, choice: Choice, series: boolean) {
  dialogs.close()
  if (m.id > 0) await library.run('Guardando…', 'set_tracks', { id: m.id, choice, series })
  else {
    if (series) {
      library.demo = { ...library.demo, choices: { ...library.demo.choices, [m.title]: choice } }
    }
    library.patch(m.id, { choice: series ? null : choice })
  }
}
export async function addSubtitle(m: Media) {
  if (m.id < 0) return notices.show('Abre un vídeo de tu equipo para añadir subtítulos.')
  if (needsApp() || !(await library.run('Leyendo subtítulos…', 'subtitle', { id: m.id }))) return
  files.forget(m.id)
  await inspect(m)
}
export function locate(m: Media) {
  dialogs.show(library.offline(m) ? 'Carpeta sin conexión' : 'Localizar episodio', { m })
}
export async function reveal(id: number, folder = false) {
  menu.close()
  if (id < 0 || library.sample) return notices.show('Las carpetas del ejemplo no existen en tu equipo.')
  await invoke('reveal', { id, folder }).catch(notices.fail)
}
export function details(m: Media) {
  if (!router.revealed.includes(m.id)) router.revealed.push(m.id)
  dialogs.show('Detalles', { m })
  inspect(m)
}
/** Elige una portada para la serie, o vuelve a la que haya junto a los archivos. */
export const setCover = (m: Media, clear = false) => apply(m.id, 'set_cover', { clear })
