import { clone, readSettings, skins, type Settings } from '../lib/settings'
const system = matchMedia('(prefers-color-scheme:light)')
/** Los cambios de Ajustes se ven al momento y se guardan al confirmarlos. */
class Preferences {
  saved = $state(readSettings(localStorage.getItem('prefs')))
  draft = $state<Settings>()
  #systemLight = $state(system.matches)
  dirty = $derived(!!this.draft && JSON.stringify(this.draft) !== JSON.stringify(this.saved))
  look = $derived(this.draft ?? this.saved)
  light = $derived(this.look.theme === 'light' || (this.look.theme === 'system' && this.#systemLight))
  constructor() {
    system.addEventListener('change', () => (this.#systemLight = system.matches))
  }
  edit() {
    this.draft = clone(this.saved)
  }
  save() {
    if (this.draft) this.saved = clone(this.draft)
  }
  discard() {
    this.draft = undefined
  }
  /** Resumen de lo que se perdería al salir sin guardar. */
  changes = $derived.by(() => {
    const { draft, saved } = this
    if (!draft || !this.dirty) return []
    if (draft.skin !== saved.skin && !draft.skinAuto) {
      return [
        `Cambiaste la skin del reproductor a ${skins[draft.skin]}.`,
        `Si descartas los cambios, conservarás ${skins[saved.skin]}.`,
      ]
    }
    return ['Hay cambios en Ajustes que todavía no se han guardado.']
  })
}
export const preferences = new Preferences()
