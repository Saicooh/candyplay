import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
export const native = isTauri()
export const win = native ? getCurrentWindow() : null
