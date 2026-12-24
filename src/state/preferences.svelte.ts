import { invoke } from '@tauri-apps/api/core'
import { clone, readSettings, skins, type Settings } from '../lib/settings'
import { notices } from './notices.svelte'
export type TokenSource = 'saved' | 'environment' | 'none' | 'unavailable'
const system = matchMedia('(prefers-color-scheme:light)')
/** Los cambios de Ajustes se ven al momento y se guardan al confirmarlos. */
class Preferences {
  saved = $state(readSettings(localStorage.getItem('prefs')))
  draft = $state<Settings>()
  // El token nunca forma parte de Settings, que se serializa en localStorage y se usa al reproducir.
  tokenSource = $state<TokenSource>('none')
  tokenDraft = $state<string | null>() // undefined conserva el anterior, null solicita eliminarlo
  tokenRevision = $state(0)
  saving = $state(false)
  #systemLight = $state(system.matches)
  dirty = $derived(
    !!this.draft &&
      (this.tokenDraft !== undefined || JSON.stringify(this.draft) !== JSON.stringify(this.saved)),
  )
  look = $derived(this.draft ?? this.saved)
  light = $derived(this.look.theme === 'light' || (this.look.theme === 'system' && this.#systemLight))
  constructor() {
    system.addEventListener('change', () => (this.#systemLight = system.matches))
  }
  edit() {
    this.draft = clone(this.saved)
  }
  async save() {
    if (this.saving || !this.draft) return false
    if (this.tokenDraft !== undefined) {
      this.saving = true
      try {
        this.tokenSource = await invoke<TokenSource>('set_tmdb_token', { token: this.tokenDraft })
        this.tokenDraft = undefined
        this.tokenRevision++
      } catch (e) {
        notices.fail(e)
        return false
      } finally {
        this.saving = false
      }
    }
    this.saved = clone(this.draft)
    return true
  }
  discard() {
    this.tokenDraft = undefined
    this.draft = undefined
  }
  /** Resumen de lo que se perdería al salir sin guardar. */
  changes = $derived.by(() => {
    const { draft, saved } = this
    if (!draft || !this.dirty) return []
    if (this.tokenDraft === null) return ['Al guardar se eliminará el token de TMDB de Windows.']
    if (this.tokenDraft !== undefined) return ['Hay un nuevo token de TMDB pendiente de guardar.']
    if (draft.skin !== saved.skin && !draft.skinAuto) {
      return [
        `Nuevo estilo del reproductor · ${skins[draft.skin]}`,
        `Si descartas los cambios, conservarás ${skins[saved.skin]}.`,
      ]
    }
    return ['Hay cambios en Ajustes que todavía no se han guardado.']
  })
}
export const preferences = new Preferences()
