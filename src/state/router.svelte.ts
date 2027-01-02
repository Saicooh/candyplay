import { tick } from 'svelte'
import type { Section } from '../lib/settings'
import type { Placed } from '../lib/placing'
import type { Media, Series, Status } from '../lib/types'
import { dialogs } from './dialogs.svelte'
import { library } from './library.svelte'
import { preferences, type Later } from './preferences.svelte'
export type View =
  'home' | 'library' | 'lists' | 'explore' | 'calendar' | 'together' | 'folders' | 'history' | 'settings'
export type Tab = Status | 'all'
export const PAGE = 60
const narrow = matchMedia('(max-width: 900px)')

class Router {
  body!: HTMLElement
  searchbox!: HTMLInputElement
  view = $state<View>('home')
  selected = $state('')
  season = $state(1)
  query = $state('')
  listQuery = $state('')
  stats = $state(false)
  /** One visit to the local year summary, without changing the saved statistics source. */
  showYear = false
  searchTab = $state<Tab>('all')
  tab = $state<Tab | 'hidden'>('all')
  sort = $state<'recent' | 'name'>('recent')
  within = $state(0)
  listing = $state(localStorage.getItem('layout') === 'list')
  /** Whether the series page lists its episodes in rows instead of cards. */
  slim = $state(localStorage.getItem('episodeLayout') === 'list')
  settingsTab = $state<Section>('appearance')
  days = $state(7)
  rows = $state(PAGE)
  compact = $state(narrow.matches)
  drawer = $state(false)
  identifying = $state.raw<{
    m: Media
    as?: Media
    draft?: { query: string; title: string; season: number; episode: number }
    /** Several files to identify together, and what the user has chosen for them so far. */
    many?: Media[]
    placing?: { files: Placed[]; query: string; title: string; season?: number | null }
  }>()
  revealed = $state<number[]>([])
  active = $derived(library.series.find((s) => s.title === this.selected))
  page = $derived(
    this.identifying ? 'identify' : this.active ? 'series' : this.query.trim() ? 'results' : this.view,
  )
  #next = () => {}
  #later: Later = {}
  #scroll = 0
  #historyId?: number
  #beforeSearch?: () => void

  search(value: string) {
    if (!value.trim()) {
      this.clearSearch()
      this.searchbox.value = ''
      return
    }

    if (this.page !== 'results') {
      const { selected, season, identifying, revealed, rows } = this
      const top = this.body.scrollTop
      const episodes = this.body.querySelector('.episodes')?.scrollTop ?? 0
      const scroll = this.#scroll
      const history = this.#historyId
      this.#beforeSearch = async () => {
        // Recheck the selection in case the series was renamed or the file identified during search.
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
    this.searchTab = 'all'
    this.rows = PAGE
    this.body.scrollTop = 0
  }

  clearSearch() {
    const restore = this.page === 'results' ? this.#beforeSearch : undefined
    this.query = ''
    this.#beforeSearch = undefined
    restore?.()
  }

  hidden = (m: Media) =>
    preferences.saved.spoilers && !library.reached(m) && !this.revealed.includes(m.id)

  go(view: View, section: Section = 'appearance') {
    // Returning from search should preserve the current settings draft.
    const returning = view === 'settings' && this.view === view && this.page !== view
    if (preferences.dirty && !returning) {
      return this.ask(() => this.go(view, section), { view, section })
    }
    this.drawer = false
    this.#beforeSearch = undefined
    this.query = ''
    this.selected = ''
    this.identifying = undefined
    this.within = 0
    this.listQuery = ''
    this.stats = false
    this.showYear = false
    this.rows = PAGE
    this.view = view
    this.body.scrollTop = 0
    this.tab = 'all'
    if (returning) return
    if (view === 'settings') preferences.edit()
    else preferences.discard()
    this.settingsTab = section
  }

  ask(next: () => void, later: Later = {}) {
    if (preferences.saving) return
    this.#next = next
    this.#later = later
    dialogs.show('saveSettings')
  }
  async settle(save: boolean) {
    if (preferences.saving) return
    if (save && !(await preferences.save(this.#later))) {
      dialogs.close()
      return
    }
    preferences.discard()
    // Cancelling the file picker can leave Settings visible.
    if (this.view === 'settings') preferences.edit()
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
      if (changedSeason && getComputedStyle(row.parentElement).overflowY === 'visible') {
        row.scrollIntoView({ block: 'nearest' })
        return
      }
      this.#align(row.parentElement, row)
    }
  }
  #align(list: HTMLElement, row: HTMLElement) {
    // Rows leave space to show the previous episode as well.
    const align = () => (list.scrollTop = row.offsetTop - (this.slim ? row.offsetHeight : 0))
    align()
    // Episodes that come into view replace their estimated height with the real one.
    requestAnimationFrame(() => requestAnimationFrame(align))
  }
  /** Changes the layout and keeps the same episodes in view. */
  layEpisodes = async (slim: boolean) => {
    if (slim === this.slim) return
    const list = this.body.querySelector<HTMLElement>('.episodes')!
    const own = getComputedStyle(list).overflowY !== 'visible'
    const { top, bottom } = (own ? list : this.body).getBoundingClientRect()
    const shown = ([...list.children] as HTMLElement[]).filter((e) => {
      const box = e.getBoundingClientRect()
      const middle = (box.top + box.bottom) / 2
      return middle > top && middle < bottom
    })
    const row = shown.find((e) => e.matches('.now')) ?? shown[0]
    this.slim = slim
    await tick()
    if (!row) return
    if (own) this.#align(list, row)
    else row.scrollIntoView({ block: 'nearest' })
  }
  async back() {
    const from = this.selected
    this.selected = ''
    await tick()
    this.body.scrollTop = this.#scroll
    const selector =
      this.page === 'history' && this.#historyId != null
        ? `[data-history="${this.#historyId}"]`
        : `[data-series="${CSS.escape(from)}"]`
    this.body.querySelector<HTMLElement>(selector)?.focus({ preventScroll: true })
  }

  async focusEpisode(m: Media) {
    await tick()
    const button = this.body.querySelector<HTMLElement>(`[data-media="${m.id}"]`)
    button?.focus({ preventScroll: true })
    button?.closest('.row,.table-row,.episode')?.scrollIntoView({ block: 'nearest' })
  }
  resized() {
    this.compact = narrow.matches
    if (!this.compact) this.drawer = false
  }
}
export const router = new Router()
