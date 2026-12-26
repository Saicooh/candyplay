import { invoke } from '@tauri-apps/api/core'
import { t } from '../lib/i18n'
import { clone, defaults, readSettings, skins, type Section, type Settings } from '../lib/settings'
import { notices } from './notices.svelte'
import type { View } from './router.svelte'
export type TokenSource = 'saved' | 'environment' | 'none' | 'unavailable'
/** Lo que queda por hacer cuando la ventana se recarga para cambiar de idioma. */
export type Later = { view?: View; section?: Section; play?: number; close?: boolean }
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
  async save(later: Later = {}) {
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
    const spoken = this.saved.language
    // Una carpeta a medio leer no podría entregar su resultado a la ventana recargada
    this.saving = true
    while (this.draft.language !== spoken && notices.busy) await new Promise((r) => setTimeout(r, 200))
    this.saving = false
    const saved = clone(this.draft)
    // Si nadie eligió otro, el idioma de los subtítulos sigue al de Candyplay
    if (saved.language !== spoken && saved.subs === defaults.subs)
      Object.assign(saved, { subs: undefined })
    this.saved = saved
    if (saved.language !== spoken && !later.close) {
      localStorage.setItem('prefs', JSON.stringify(saved))
      sessionStorage.setItem('reloaded', JSON.stringify(later))
      location.reload()
      // Lo que esperaba a que se guardara no debe empezar en una ventana que se va
      return new Promise<never>(() => {})
    }
    return true
  }
  /** La ventana se acaba de recargar para cambiar de idioma. Solo lo dice una vez. */
  reloaded(): Later | null {
    const later = JSON.parse(sessionStorage.getItem('reloaded') ?? 'null')
    sessionStorage.removeItem('reloaded')
    return later
  }
  discard() {
    this.tokenDraft = undefined
    this.draft = undefined
  }
  /** Resumen de lo que se perdería al salir sin guardar. */
  changes = $derived.by(() => {
    const { draft, saved } = this
    if (!draft || !this.dirty) return []
    if (this.tokenDraft === null) return [t('unsaved.tokenRemoved')]
    if (this.tokenDraft !== undefined) return [t('unsaved.tokenAdded')]
    if (draft.skin !== saved.skin && !draft.skinAuto) {
      return [
        t('unsaved.skin', { skin: skins[draft.skin] }),
        t('unsaved.keptSkin', { skin: skins[saved.skin] }),
      ]
    }
    return [t('unsaved.some')]
  })
}
export const preferences = new Preferences()
