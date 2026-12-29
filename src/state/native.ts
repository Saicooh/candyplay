import { invoke, isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { section } from '../lib/i18n'
export const native = isTauri()
export const win = native ? getCurrentWindow() : null
/** Rust and the player have no locale files of their own. */
export const shareTexts = () =>
  invoke('speak', { texts: { native: section('native'), player: section('player') } })
