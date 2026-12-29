import { t } from '../lib/i18n'
import { artwork } from '../state/artwork.svelte'
import { library } from '../state/library.svelte'
import { notices } from '../state/notices.svelte'
import { dayAt, localIndex, seasonAt, type Card, type Mode } from './anime'

function readSaved(): Card[] {
  try {
    const items = JSON.parse(localStorage.getItem('plannedAnime') ?? '[]')
    if (Array.isArray(items))
      return items.filter((a) => a?.id && a.title && a.coverImage && a.startDate && a.isAdult === false)
  } catch {
    /* Keep the local library available if storage is corrupt. */
  }
  return []
}

class Discovery {
  now = $state(Date.now())
  today = $derived(dayAt(this.now))
  online = $state(0)
  local = $derived(localIndex(library.visible, (m) => artwork.of(m)?.linkedId))
  hidden = $derived(localIndex(library.hidden, (m) => artwork.of(m)?.linkedId))
  visible = (a: Card) =>
    a?.isAdult === false &&
    !this.hidden.has(a.id) &&
    !library.isHidden(a.title.romaji || '') &&
    !library.isHidden(a.title.english || '')
  saved = $state.raw(readSaved())
  planned = $derived(new Set(this.saved.map((a) => a.id)))
  mode = $state<Mode>('trending')
  term = $state('')
  input = $state('')
  page = $state(1)
  choose(mode: Mode, term = '') {
    this.page = 1
    this.mode = mode
    this.input = this.term = term
    this.genre = ''
  }
  genre = $state('')
  period = $state(seasonAt(Date.now()))
  selected = $state<number>()
  mount = () => {
    const update = () => {
      this.now = Date.now()
    }
    const retry = () => {
      update()
      this.online++
    }
    const timer = setInterval(update, 30000)
    window.addEventListener('online', retry)
    window.addEventListener('focus', update)
    return () => {
      clearInterval(timer)
      window.removeEventListener('online', retry)
      window.removeEventListener('focus', update)
    }
  }
  toggle(a: Card) {
    const next = this.planned.has(a.id)
      ? this.saved.filter((item) => item.id !== a.id)
      : [a, ...this.saved]
    try {
      localStorage.setItem('plannedAnime', JSON.stringify(next))
      this.saved = next
    } catch (e) {
      notices.fail(e)
    }
  }
}
export const discovery = new Discovery()

// Ignore a slow response if the user has already changed the day, query or page.
export class Resource<T> {
  data = $state.raw<T>()
  error = $state('')
  busy = $state(false)
  private revision = $state(0)
  retry = () => this.revision++
  constructor(read: () => Promise<T> | undefined) {
    $effect(() => {
      this.revision
      discovery.online
      let active = true
      const task = read()
      this.data = undefined
      this.error = ''
      this.busy = !!task
      task
        ?.then(
          (result) => {
            if (active) this.data = result
          },
          (e) => {
            if (active) this.error = typeof e === 'string' ? e : t('native.anilist.unreachable')
          },
        )
        .finally(() => {
          if (active) this.busy = false
        })
      return () => {
        active = false
      }
    })
  }
}
