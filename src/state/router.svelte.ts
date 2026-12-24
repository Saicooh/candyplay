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
  identifying = $state.raw<{
    m: Media
    as?: Media
    draft?: { query: string; title: string; season: number; episode: number }
  }>()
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
  #historyId?: number
  #beforeSearch?: () => void

  /** Una búsqueda temporal conserva la serie, la temporada y el punto de lectura. */
  search(value: string) {
    if (!value.trim()) {
      this.clearSearch()
      this.searchbox.value = ''
      return
    }
    // Una serie abierta desde los resultados también es un punto al que volver.
    if (this.page !== 'Resultados') {
      const { selected, season, identifying, revealed, rows } = this
      const top = this.body.scrollTop
      const episodes = this.body.querySelector('.episodes')?.scrollTop ?? 0
      const scroll = this.#scroll
      const history = this.#historyId
      this.#beforeSearch = async () => {
        // Durante la búsqueda la serie puede cambiar de nombre y el archivo quedar identificado.
        const s = library.series.find((x) => x.title === selected)
        this.selected = s?.title ?? ''
        this.season = !s || s.items.some((m) => m.season === season) ? season : s.current.season
        this.identifying =
          identifying && library.find(identifying.m.id)?.unsure ? identifying : undefined
        this.revealed = revealed
        this.rows = rows
        this.#scroll = scroll
        this.#historyId = history
        await tick()
        this.body.scrollTop = top
        this.body.querySelector('.episodes')?.scrollTo(0, episodes)
      }
    }
    this.query = value
    this.selected = ''
    this.identifying = undefined
    this.searchTab = 'Todas'
    this.rows = PAGE
    this.body.scrollTop = 0
  }
  /** Con una serie o un archivo abierto desde los resultados, solo se vacía el buscador. */
  clearSearch() {
    const restore = this.page === 'Resultados' ? this.#beforeSearch : undefined
    this.query = ''
    this.#beforeSearch = undefined
    restore?.()
  }

  hidden = (m: Media) => preferences.saved.spoilers && !started(m) && !this.revealed.includes(m.id)

  go(view: View, section = 'Apariencia') {
    // Volver a Ajustes desde una búsqueda no abandona los cambios sin guardar.
    const returning = view === 'Ajustes' && this.view === view && this.page !== view
    if (preferences.dirty && !returning) return this.ask(() => this.go(view, section))
    this.drawer = false
    this.#beforeSearch = undefined
    this.query = ''
    this.selected = ''
    this.identifying = undefined
    this.within = 0
    this.rows = PAGE
    this.view = view
    this.body.scrollTop = 0
    const current = library.series.some((s) => s.status === 'En curso')
    this.tab = view === 'Inicio' && current ? 'En curso' : 'Todas'
    if (returning) return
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
    // El selector de archivos se puede cancelar y dejar Ajustes a la vista.
    if (this.view === 'Ajustes') preferences.edit()
    dialogs.close()
    this.#next()
  }
  async open(s: Series, history?: Media) {
    this.#scroll = this.body.scrollTop
    this.#historyId = history?.id
    this.selected = s.title
    this.season = history?.season ?? s.current.season
    this.revealed = []
    this.body.scrollTop = 0
    await tick()
    this.body.querySelector<HTMLElement>('.back')?.focus({ preventScroll: true })
    if (history) await this.focusEpisode(history)
    else this.scrollToEpisode()
  }
  scrollToEpisode(changedSeason = false) {
    const row = this.body.querySelector<HTMLElement>('.episode.now')
    if (row?.parentElement) {
      // En ventanas bajas se desplaza toda la ficha. Al abrirla dejamos la portada a la vista.
      if (changedSeason && getComputedStyle(row.parentElement).overflowY === 'visible') {
        row.scrollIntoView({ block: 'nearest' })
        return
      }
      row.parentElement.scrollTop = Math.max(0, row.offsetTop - row.offsetHeight)
    }
  }
  async back() {
    const from = this.selected
    this.selected = ''
    await tick()
    this.body.scrollTop = this.#scroll
    const selector =
      this.page === 'Historial' && this.#historyId != null
        ? `[data-history="${this.#historyId}"]`
        : `[data-series="${CSS.escape(from)}"]`
    this.body.querySelector<HTMLElement>(selector)?.focus({ preventScroll: true })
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
