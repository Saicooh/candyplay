import { tick } from 'svelte'
import type { Review } from '../lib/activity'
import type { Release } from '../lib/news'
import type { Card } from '../discovery/anime'
import type { Person } from '../lib/rooms'
import type { AutoCopy, Comparison, Folder, Media, Series } from '../lib/types'
import { library } from './library.svelte'
export type DialogName =
  | 'shelves'
  | 'route'
  | 'guide'
  | 'news'
  | 'anime'
  | 'activity'
  | 'merge'
  | 'syncHistory'
  | 'extras'
  | 'gaps'
  | 'sequels'
  | 'episodeTag'
  | 'roulette'
  | 'forgetFolder'
  | 'saveSettings'
  | 'addFolder'
  | 'sample'
  | 'tracks'
  | 'details'
  | 'match'
  | 'interrupted'
  | 'offline'
  | 'edit'
  | 'locate'
  | 'remove'
  | 'versions'
  | 'rename'
  | 'seasonTotal'
  | 'parts'
  | 'queue'
  | 'copies'
  | 'restore'
  | 'report'
  | 'marks'
  | 'otherVersion'
  | 'measure'
  | 'watched'
  | 'update'
  | 'roomAlone'
  | 'roomChange'
  | 'roomEnd'
  | 'roomHost'
  | 'roomKick'
const focus: Partial<Record<DialogName, string>> = {
  anime: '.cover .icon',
  copies: '.list .btn',
  activity: '.dialog-title .icon',
  merge: '.dialog-title .icon',
  syncHistory: '.dialog-title .icon',
  episodeTag: 'select',
  edit: 'form input',
  match: 'form input',
  news: '.highlights button',
  rename: 'form input',
  seasonTotal: 'form input',
  tracks: 'input:checked',
  versions: '.primary:enabled',
}
class Dialogs {
  element!: HTMLDialogElement
  name = $state<DialogName>()
  shown = $state(false)
  folder = $state.raw<Folder>()
  anime = $state.raw<Card>()
  review = $state.raw<Review>()
  /** Only startup restricts the dialog to unread versions. Settings opens the full archive. */
  pendingNews = $state.raw<readonly Release[]>()
  airing = $state<number>()
  copies = $state.raw<AutoCopy[]>()
  copy = $state.raw<Comparison>()
  person = $state.raw<Person>()
  /** A new key resets the form even when reopening the same dialog. */
  turn = $state(0)
  #media = $state.raw<Media>()
  media = $derived(this.#media && (library.find(this.#media.id) ?? this.#media))
  async show(
    name: DialogName,
    about: {
      m?: Media
      folder?: Folder
      copies?: AutoCopy[]
      copy?: Comparison
      anime?: Card
      review?: Review
      pendingNews?: readonly Release[]
      airing?: number
      person?: Person
    } = {},
  ) {
    menu.close()
    this.name = name
    this.turn++
    this.#media = about.m
    this.folder = about.folder
    this.anime = about.anime
    this.review = about.review
    this.pendingNews = about.pendingNews
    this.airing = about.airing
    this.copies = about.copies
    this.copy = about.copy
    this.person = about.person
    if (!this.element.open) this.element.showModal()
    this.shown = true
    await tick()
    if (name === 'anime') this.element.scrollTop = 0
    const first = ['forgetFolder', 'remove', 'roomEnd', 'roomKick'].includes(name)
      ? '.actions .plain'
      : (focus[name] ?? '.actions .primary:enabled')
    this.element.querySelector<HTMLElement>(first)?.focus()
  }
  close = () => this.element.close()
}

class Menu {
  media = $state.raw<Media>()
  series = $state.raw<Series>()
  shown = $derived(!!this.media || !!this.series)
  right = $state(0)
  top = $state(0)
  height = $state(0)
  #from: HTMLElement | undefined
  async open(e: MouseEvent, about: { m?: Media; series?: Series }) {
    this.#from = e.currentTarget as HTMLElement
    const box = this.#from.getBoundingClientRect()
    this.media = about.m
    this.series = about.series
    const point = e.type === 'contextmenu' && (e.clientX || e.clientY)
    const top = point ? e.clientY : box.bottom + 6
    this.right = Math.max(8, innerWidth - box.right)
    this.top = top
    await tick()
    const popup = document.querySelector<HTMLElement>('.popup')
    if (!popup) return
    if (point) this.right = Math.max(8, innerWidth - e.clientX - popup.offsetWidth)
    this.right = Math.min(this.right, innerWidth - popup.offsetWidth - 8)
    this.top = Math.max(8, Math.min(top, innerHeight - this.height - 12))
    popup.querySelector<HTMLElement>('button:enabled')?.focus({ preventScroll: true })
  }
  close = () => {
    if (document.activeElement?.closest('.popup')) this.#from?.focus({ preventScroll: true })
    this.#from = undefined
    this.media = this.series = undefined
  }
  keys = (e: KeyboardEvent) => {
    const list = [...document.querySelectorAll<HTMLElement>('.popup button:enabled')]
    if (!list.length) return
    const at = list.indexOf(document.activeElement as HTMLElement)
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key]
    if (step) list[(at + step + list.length) % list.length].focus()
    else if (e.key === 'Home') list[0].focus()
    else if (e.key === 'End') list.at(-1)?.focus()
    else if (e.key === 'Escape' || e.key === 'Tab') this.close()
    else return
    e.preventDefault()
    e.stopPropagation()
  }
}
export const menu = new Menu()
export const dialogs = new Dialogs()
