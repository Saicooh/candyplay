import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
/** En el navegador solo funciona la biblioteca de ejemplo. */
export const native = isTauri()
export const win = native ? getCurrentWindow() : null
