import { invoke } from '@tauri-apps/api/core'
import { plural } from '../lib/format'
import type { Comparison } from '../lib/types'
import { dialogs } from '../state/dialogs.svelte'
import { library } from '../state/library.svelte'
import { notices } from '../state/notices.svelte'
import { needsApp } from './episodes'

export async function saveCopy() {
  if (needsApp()) return
  try {
    const count = await invoke<number | null>('export')
    if (count !== null) notices.show(`Copia guardada con ${plural(count, 'episodio')}.`)
  } catch (e) {
    notices.fail(e)
  }
}
/** Compara una copia con la biblioteca antes de cambiar nada. */
export async function readCopy() {
  if (needsApp()) return
  try {
    const copy = await invoke<Comparison | null>('read_backup')
    if (copy) dialogs.show('Restaurar historial', { copy })
  } catch (e) {
    notices.fail(e)
  }
}
export async function restore(path: string, keep: 'furthest' | 'mine' | 'copy') {
  dialogs.close()
  if (await library.run('Restaurando…', 'restore', { path, keep })) notices.show('Historial restaurado.')
}
