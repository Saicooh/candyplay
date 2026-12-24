import { tick } from 'svelte'
import type { Comparison, Folder, Media, Series } from '../lib/types'
import { library } from './library.svelte'
export type DialogName =
  | 'Quitar carpeta'
  | '¿Guardar los cambios?'
  | 'Añadir carpeta'
  | 'Ejemplo'
  | 'Pistas de la serie'
  | 'Detalles'
  | 'Ficha e imágenes'
  | 'Reproducción interrumpida'
  | 'Carpeta sin conexión'
  | 'Editar episodio'
  | 'Localizar episodio'
  | 'Quitar episodio'
  | 'Elegir versión'
  | 'Cambiar nombre'
  | 'Episodios de la temporada'
  | 'Cola de reproducción'
  | 'Restaurar historial'
  | 'Introducción y créditos'
  | 'Seguir en otra versión'
  | 'Ajustar la imagen a este equipo'
/** Selector del control que recibe el foco cuando no es el botón principal. */
const focus: Partial<Record<DialogName, string>> = {
  'Editar episodio': 'form input',
  'Ficha e imágenes': 'form input',
  'Cambiar nombre': 'form input',
  'Episodios de la temporada': 'form input',
  'Pistas de la serie': 'input:checked',
  'Elegir versión': '.primary:enabled',
}
class Dialogs {
  element!: HTMLDialogElement
  name = $state<DialogName>()
  folder = $state.raw<Folder>()
  copy = $state.raw<Comparison>()
  /** Cambia cada vez que se abre, para empezar siempre con los datos actuales. */
  turn = $state(0)
  #media = $state.raw<Media>()
  /** El episodio al que se refiere, con sus datos más recientes. */
  media = $derived(this.#media && (library.find(this.#media.id) ?? this.#media))
  async show(name: DialogName, about: { m?: Media; folder?: Folder; copy?: Comparison } = {}) {
    menu.close()
    this.name = name
    this.turn++
    this.#media = about.m
    this.folder = about.folder
    this.copy = about.copy
    if (!this.element.open) this.element.showModal()
    // Intro confirma lo principal, salvo al quitar algo.
    await tick()
    const first = name.startsWith('Quitar')
      ? '.actions .plain'
      : (focus[name] ?? '.actions .primary:enabled')
    this.element.querySelector<HTMLElement>(first)?.focus()
  }
  close = () => this.element.close()
}
/** Menú de un episodio o de una serie, junto al botón que lo abre. */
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
    this.right = Math.max(8, innerWidth - box.right)
    this.top = box.bottom + 6
    await tick()
    const popup = document.querySelector<HTMLElement>('.popup')
    if (!popup) return
    this.right = Math.min(this.right, innerWidth - popup.offsetWidth - 8)
    this.top = Math.max(8, Math.min(box.bottom + 6, innerHeight - this.height - 12))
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
