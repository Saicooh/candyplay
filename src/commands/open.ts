import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { tick } from 'svelte'
import type { Snapshot } from '../lib/types'
import { dialogs } from '../state/dialogs.svelte'
import { library } from '../state/library.svelte'
import { native } from '../state/native'
import { notices } from '../state/notices.svelte'
import { queue } from '../state/queue.svelte'
import { preferences } from '../state/preferences.svelte'
import { router } from '../state/router.svelte'
import { needsApp } from './episodes'
import { play } from './playback.svelte'

/** Muestra lo que se acaba de abrir y lo reproduce si es un solo vídeo. */
async function land(data: Snapshot) {
  await tick()
  if (preferences.dirty) return router.ask(() => land(data))
  router.go('Inicio')
  const m = data.items.find((i) => i.id === data.opened)
  if (m) await play(m)
}
export async function open(label: string, command: string, args: Record<string, unknown> = {}) {
  const data = await library.run(label, command, args)
  if (data) await land(data)
}
export function chooseFile() {
  if (preferences.dirty) return router.ask(chooseFile)
  dialogs.close()
  if (!needsApp()) open('Abriendo archivo…', 'choose')
}
export function toggleExample() {
  if (preferences.dirty) return router.ask(toggleExample)
  library.toggleSample()
  queue.clear()
  router.go('Inicio')
}
/** Carga la biblioteca y atiende los archivos que se sueltan en la ventana. */
export function start() {
  if (!native) return
  const receive = (data: Snapshot) => {
    notices.busy = ''
    library.receive(data)
    library.scans++
    return land(data)
  }
  const events = [
    listen('scanning', () => (notices.busy = 'Buscando vídeos…')),
    listen<Snapshot>('imported', (e) => {
      dialogs.close()
      receive(e.payload)
    }),
    listen<string>('failed', (e) => notices.fail(e.payload)),
  ]
  invoke<Snapshot>('startup').then(receive).catch(notices.fail)
  return () => events.forEach((f) => f.then((remove) => remove()))
}
