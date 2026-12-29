import { invoke } from '@tauri-apps/api/core'
import { t } from '../lib/i18n'
import {
  clone,
  defaults,
  readSettings,
  serializeSettings,
  skins,
  type Section,
  type Settings,
} from '../lib/settings'
import { notices } from './notices.svelte'
import type { View } from './router.svelte'
export type TokenSource = 'saved' | 'environment' | 'none' | 'unavailable'
/** Actions to resume after a language change reloads the window. */
export type Later = { view?: View; section?: Section; play?: number; close?: boolean }
const system = matchMedia('(prefers-color-scheme:light)')

class Preferences {
  saved = $state(readSettings(localStorage.getItem('prefs')))
  draft = $state<Settings>()
  // Keep the token out of Settings, which is serialized to localStorage and sent to mpv.
  tokenSource = $state<TokenSource>('none')
  tokenDraft = $state<string | null>() // Use null to delete the saved token and undefined to keep it.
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
  persist() {
    localStorage.setItem('prefs', serializeSettings(this.saved))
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
    // A reload would discard the result of a pending folder scan.
    this.saving = true
    while (this.draft.language !== spoken && notices.busy) await new Promise((r) => setTimeout(r, 200))
    this.saving = false
    const saved = clone(this.draft)
    // Let the default subtitle language follow the new UI language.
    if (saved.language !== spoken && saved.subs === defaults.subs)
      Object.assign(saved, { subs: undefined })
    this.saved = saved
    if (saved.language !== spoken && !later.close) {
      this.persist()
      sessionStorage.setItem('reloaded', JSON.stringify(later))
      location.reload()
      // Leave the caller suspended. The new window resumes the pending action.
      return new Promise<never>(() => {})
    }
    return true
  }

  reloaded(): Later | null {
    const later = JSON.parse(sessionStorage.getItem('reloaded') ?? 'null')
    sessionStorage.removeItem('reloaded')
    return later
  }
  discard() {
    this.tokenDraft = undefined
    this.draft = undefined
  }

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
