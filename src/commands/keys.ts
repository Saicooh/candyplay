import { keyName, shortcuts } from '../lib/shortcuts'
import { dialogs, menu } from '../state/dialogs.svelte'
import { preferences } from '../state/preferences.svelte'
import { router } from '../state/router.svelte'
import { addFolder } from './folders.svelte'
import { chooseFile } from './open'

/** Atajos de la biblioteca. Los del vídeo los atiende el reproductor. */
export function shortcut(e: KeyboardEvent) {
  if (dialogs.element.open || menu.shown) return
  const { keys } = preferences.saved
  const pressed = keyName(e)
  const id = shortcuts.find((s) => s.where === 'Biblioteca' && keys[s.id] === pressed)?.id
  const typing = e.target instanceof HTMLInputElement && !e.ctrlKey && !e.altKey && !/^F\d/.test(e.key)
  if (id && !typing) {
    e.preventDefault()
    if (id === 'search') {
      router.searchbox.focus()
      router.searchbox.select()
    } else if (id === 'open') chooseFile()
    else addFolder()
  } else if (e.key === 'Escape') leave()
}
/** Esc vuelve un paso atrás. */
function leave() {
  if (router.drawer) {
    router.drawer = false
    document.querySelector<HTMLElement>('.burger')?.focus()
  } else if (router.identifying) router.identifying = undefined
  else if (router.active) router.back()
  else if (router.query) {
    router.query = ''
    router.searchbox.blur()
  } else if (router.view !== 'Inicio') router.go('Inicio')
}
/** Las flechas recorren las portadas según su posición en pantalla. */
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
