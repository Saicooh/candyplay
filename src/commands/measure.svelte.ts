import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { sameScreen, type Cost, type Measured, type Screen } from '../lib/picture'
import { native } from '../state/native'
import { notices } from '../state/notices.svelte'

function stored(): Measured | undefined {
  try {
    return JSON.parse(localStorage.getItem('measured') ?? '') ?? undefined
  } catch {
    return undefined
  }
}
/** La última prueba de este equipo y si la pantalla sigue siendo la misma. */
class Equipment {
  measured = $state.raw(stored())
  screen = $state.raw<Screen>()
  changed = $derived(!!this.measured && !!this.screen && !sameScreen(this.measured, this.screen))
  async look() {
    if (native) this.screen = await invoke<Screen>('screen').catch(() => undefined)
  }
  /** Mide lo que tarda cada modelo. No devuelve nada si se cancela, y la prueba anterior se conserva. */
  async measure(progress: (done: number, total: number) => void) {
    const heard = await listen<[number, number]>('measuring', (e) => progress(...e.payload))
    try {
      await this.look()
      const costs = await invoke<Cost[]>('measure')
      if (!costs.length || !this.screen) return
      this.measured = { ...this.screen, costs }
      localStorage.setItem('measured', JSON.stringify(this.measured))
      return this.measured
    } catch (e) {
      notices.fail(e)
    } finally {
      heard()
    }
  }
}
export const equipment = new Equipment()
