import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { sameScreen, type Cost, type Lossless, type Measured, type Screen } from '../lib/picture'
import { native } from '../state/native'
import { notices } from '../state/notices.svelte'
import { preferences } from '../state/preferences.svelte'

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
  lossless = $state.raw<Lossless>()
  changed = $derived(!!this.measured && !!this.screen && !sameScreen(this.measured, this.screen))
  async look() {
    if (native) this.screen = await invoke<Screen>('screen').catch(() => undefined)
  }
  /** El modo Fluido elegido genera imágenes con Lossless Scaling. */
  get generates() {
    const { smooth, lossless } = preferences.look
    return smooth && lossless && !!this.lossless?.installed && this.lossless.supported
  }
  /** Busca Lossless Scaling cada vez que se abren los ajustes, por si se acaba de instalar. */
  async find() {
    if (native) this.lossless = await invoke<Lossless>('lossless').catch(() => undefined)
  }
  /** Mide lo que tarda cada modelo. No devuelve nada si se cancela, y la prueba anterior se conserva. */
  async measure(progress: (done: number, total: number) => void) {
    const heard = await listen<[number, number]>('measuring', (e) => progress(...e.payload))
    try {
      await this.look()
      const { lossless } = preferences.look
      const costs = await invoke<Cost[]>('measure', { lossless })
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
