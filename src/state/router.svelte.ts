import { tick } from 'svelte'
import type { Media, Series } from '../lib/types'
import { dialogs } from './dialogs.svelte'
import { started } from '../lib/series'
import { library } from './library.svelte'
import { preferences } from './preferences.svelte'
export type View = 'Inicio' | 'Biblioteca' | 'Carpetas' | 'Historial' | 'Ajustes'
/** Filas que se dibujan de una vez en las listas largas. */
export const PAGE = 60
const narrow = matchMedia('(max-width: 900px)')
/** Qué pantalla se ve y cómo se vuelve a la anterior. */
class Router {
  body!: HTMLElement
  searchbox!: HTMLInputElement
  view = $state<View>('Inicio')
  selected = $state('')
  season = $state(1)
  query = $state('')
  searchTab = $state('Todas')
  tab = $state('En curso')
  sort = $state('Actividad reciente')
  /** Carpeta que filtra la biblioteca. */
  within = $state(0)
  listing = $state(localStorage.getItem('layout') === 'list')
  settingsTab = $state('Apariencia')
  /** Periodo del historial y cuántas filas se han dibujado, para volver al mismo sitio. */
  days = $state(7)
  rows = $state(PAGE)
  compact = $state(narrow.matches)
  drawer = $state(false)
  identifying = $state.raw<{ m: Media; as?: Media }>()
  /** Episodios cuyos detalles se han pedido en esta visita. */
  revealed = $state<number[]>([])
  active = $derived(library.series.find((s) => s.title === this.selected))
  page = $derived(
    this.identifying
      ? 'Identificar'
      : this.active
        ? 'Serie'
        : this.query.trim()
          ? 'Resultados'
          : this.view,
  )
  #next = () => {}
  #scroll = 0

  hidden = (m: Media) => preferences.saved.spoilers && !started(m) && !this.revealed.includes(m.id)

  go(view: View, section = 'Apariencia') {
    if (preferences.dirty) return this.ask(() => this.go(view, section))
    this.drawer = false
    this.query = ''
    this.selected = ''
    this.identifying = undefined
    this.within = 0
    this.rows = PAGE
    this.view = view
    this.body.scrollTop = 0
    const current = library.series.some((s) => s.status === 'En curso')
    this.tab = view === 'Inicio' && current ? 'En curso' : 'Todas'
    if (view === 'Ajustes') preferences.edit()
    else preferences.discard()
    this.settingsTab = section
  }
  /** Pregunta qué hacer con los ajustes sin guardar antes de seguir. */
  ask(next: () => void) {
    if (preferences.saving) return
    this.#next = next
    dialogs.show('¿Guardar los cambios?')
  }
  async settle(save: boolean) {
    if (preferences.saving) return
    if (save && !(await preferences.save())) {
      dialogs.close()
      return
    }
    preferences.discard()
    dialogs.close()
    this.#next()
  }
  async open(s: Series) {
    this.#scroll = this.body.scrollTop
    this.selected = s.title
    this.season = s.current.season
    this.revealed = []
    this.body.scrollTop = 0
    await tick()
    const row = this.body.querySelector<HTMLElement>('.episode.now')
    if (row?.parentElement && row.offsetTop > row.offsetHeight) {
      row.parentElement.scrollTop = row.offsetTop - row.offsetHeight
    }
  }
  async back() {
    const from = this.selected
    this.selected = ''
    await tick()
    this.body.scrollTop = this.#scroll
    this.body
      .querySelector<HTMLElement>(`[data-series="${CSS.escape(from)}"]`)
      ?.focus({ preventScroll: true })
  }
  /** Devuelve el foco al episodio que se acaba de ver. */
  async focusEpisode(m: Media) {
    await tick()
    const button = this.body.querySelector<HTMLElement>(`[data-media="${m.id}"]`)
    button?.focus({ preventScroll: true })
    button?.closest('.row,.table-row')?.scrollIntoView({ block: 'nearest' })
  }
  resized() {
    this.compact = narrow.matches
    if (!this.compact) this.drawer = false
  }
}
export const router = new Router()
