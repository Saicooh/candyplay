import type { Update } from '@tauri-apps/plugin-updater'

export type Installation = {
  stage: 'available' | 'downloading' | 'ready' | 'installing' | 'downloadFailed' | 'installFailed'
  percent?: number
}

const hour = 3600000
/** Measured by the clock: timers stop while the computer sleeps. */
export function checkDue(last: number, now: number, failed: boolean) {
  return Math.abs(now - last) >= (failed ? hour / 2 : 6 * hour)
}

type Package = Pick<Update, 'download' | 'install'>

export async function installUpdate(
  update: Package,
  state: Installation,
  canRestart: () => boolean,
  renew: () => Promise<Package>,
) {
  const { stage } = state
  if (stage === 'downloading' || stage === 'installing') return
  if (stage !== 'ready') {
    state.stage = 'downloading'
    let total = 0
    let received = 0
    try {
      // Opening the installer drops the update and its download in Rust, even if Windows blocks it.
      if (stage !== 'available') update = await renew()
      await update.download((event) => {
        if (state.stage !== 'downloading') return
        if (event.event === 'Started') total = event.data.contentLength ?? 0
        if (event.event === 'Progress') received += event.data.chunkLength
        if (total > 0) state.percent = Math.min(100, Math.floor((100 * received) / total))
      })
    } catch {
      state.stage = 'downloadFailed'
      return
    } finally {
      state.percent = undefined
    }
  }

  // Wait for download() to verify the signature, even after the last progress event.
  if (!canRestart()) {
    state.stage = 'ready'
    return
  }
  state.stage = 'installing'
  try {
    await update.install()
  } catch {
    state.stage = 'installFailed'
  }
}
