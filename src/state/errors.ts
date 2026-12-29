import { invoke } from '@tauri-apps/api/core'
import { native } from './native'

let left = 20
/** Adds a problem in the interface to the report. Rust already records its own errors. */
export function record(error: unknown) {
  // A failing effect can throw on every update.
  if (!native || !(error instanceof Error) || !left) return
  left--
  const text = (error.stack || String(error)).split('\n').slice(0, 8).join('\n')
  void invoke('note_error', { text }).catch(() => {})
}
export function watchErrors() {
  addEventListener('error', (event) => record(event.error))
  addEventListener('unhandledrejection', (event) => record(event.reason))
}
