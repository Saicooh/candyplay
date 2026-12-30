import { keyName, shortcuts } from '../lib/shortcuts'
import { dialogs, menu } from '../state/dialogs.svelte'
import { preferences } from '../state/preferences.svelte'
import { router } from '../state/router.svelte'
import { addFolder } from './folders.svelte'
import { chooseFile } from './open'

export function shortcut(e: KeyboardEvent) {
  if (e.defaultPrevented || e.isComposing || dialogs.element.open || menu.shown) return
  // Escape and type-ahead belong to the open picker, even when nested in Settings.
  if (e.target instanceof HTMLOptionElement || document.querySelector(':popover-open, dialog:modal'))
    return
  const { keys } = preferences.saved
  const pressed = keyName(e)
  // An empty key name would match unassigned shortcuts.
  const id = pressed && shortcuts.find((s) => s.where === 'library' && keys[s.id] === pressed)?.id
  const typing =
    (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) &&
    !e.ctrlKey &&
    !e.altKey &&
    !/^F\d/.test(e.key)
  if (id && !typing) {
    e.preventDefault()
    if (id === 'search') {
      router.drawer = false
      router.searchbox.focus()
      router.searchbox.select()
    } else if (id === 'open') chooseFile()
    else addFolder()
  } else if (e.key === 'Escape') leave()
}

function leave() {
  if (router.drawer) {
    router.drawer = false
    document.querySelector<HTMLElement>('.burger')?.focus()
  } else if (document.activeElement === router.searchbox) {
    if (router.page === 'results') router.clearSearch()
    router.searchbox.blur()
  } else if (router.identifying) router.identifying = undefined
  else if (router.active) router.back()
  else if (router.query) {
    router.clearSearch()
    router.searchbox.focus()
  } else if (router.view !== 'home') router.go('home')
}

export function arrows(e: KeyboardEvent) {
  const cards = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('[data-series]')]
  const at = cards.indexOf(document.activeElement as HTMLElement)
  if (at < 0 || !e.key.startsWith('Arrow')) return
  const columns = Math.max(1, cards.filter((c) => c.offsetTop === cards[0].offsetTop).length)
  const next =
    cards[at + { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -columns, ArrowDown: columns }[e.key]!]
  e.preventDefault()
  next?.focus()
}
