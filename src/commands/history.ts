import { invoke } from '@tauri-apps/api/core'
import { t } from '../lib/i18n'
import type { Comparison } from '../lib/types'
import { dialogs } from '../state/dialogs.svelte'
import { library } from '../state/library.svelte'
import { notices } from '../state/notices.svelte'
import { needsApp } from './episodes'

export async function saveCopy() {
  if (needsApp()) return
  try {
    const count = await invoke<number | null>('export')
    if (count !== null) notices.show(t('notices.backupSaved', { n: count }))
  } catch (e) {
    notices.fail(e)
  }
}
/** Compara una copia con la biblioteca antes de cambiar nada. */
export async function readCopy() {
  if (needsApp()) return
  try {
    const copy = await invoke<Comparison | null>('read_backup')
    if (copy) dialogs.show('restore', { copy })
  } catch (e) {
    notices.fail(e)
  }
}
export async function restore(path: string, keep: 'furthest' | 'mine' | 'copy') {
  dialogs.close()
  if (await library.run(t('notices.restoring'), 'restore', { path, keep }))
    notices.show(t('notices.restored'))
}
