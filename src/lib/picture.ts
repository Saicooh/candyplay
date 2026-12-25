import type { Settings } from './settings.ts'

/** Cómo se amplían los vídeos más pequeños que la pantalla. */
export const scales: Record<string, string> = {
  off: 'Normal',
  lines: 'Definido',
  sharp: 'Nítido',
  fsr: 'FSR',
  nis: 'NIS',
  sgsr: 'SGSR',
  anime4k: 'Anime4K',
}
export const scaleNotes: Record<string, string> = {
  off: 'El de mpv, sin retocar las líneas.',
  lines: 'ArtCNN. Reconstruye las líneas finas en 480p y 720p.',
  sharp: 'ArtCNN. Marca más las líneas y quita ruido.',
  fsr: 'AMD FidelityFX Super Resolution 1. Rápido y con nitidez ajustable.',
  nis: 'NVIDIA Image Scaling. Rápido, también en otras tarjetas gráficas.',
  sgsr: 'Snapdragon Game Super Resolution. El más rápido.',
  anime4k: 'Redes entrenadas con anime. También retoca vídeos que no se amplían.',
}
export type Screen = { cards: string; width: number; height: number; hz: number }
/** Lossless Scaling en este equipo, y si esta copia de Candyplay sabe usarlo. */
export type Lossless = { installed: boolean; supported: boolean }
/** Milisegundos de tarjeta gráfica por imagen, o nada si el modelo no funciona. */
export type Cost = { mode: string; ms: number | null }
export type Measured = Screen & { costs: Cost[] }

/** Frecuencia habitual del anime y lo que dura cada imagen. */
const FPS = 24000 / 1001
export const BUDGET = 1000 / FPS
/** Windows quita los decimales: 239,96 Hz aparece como 239. */
const nominal = (hz: number) => ((hz + 1) % 12 ? hz : hz + 1)
/** Todas las imágenes duran lo mismo en la pantalla, sin repartir la diferencia. */
export function even(hz: number) {
  const each = nominal(hz) / 24
  return Math.abs(each - Math.round(each)) < 0.01
}
export const describe = (s: Screen) =>
  `${s.cards || 'Tarjeta gráfica desconocida'} · ${s.width} × ${s.height}` +
  (s.hz ? ` · ${nominal(s.hz)} Hz` : '')
export const sameScreen = (a: Screen, b: Screen) =>
  a.cards === b.cards && a.width === b.width && a.height === b.height && a.hz === b.hz
/** Cuánto margen deja un modelo antes de perder imágenes. */
export function room({ ms }: Cost) {
  if (ms === null) return 'No funciona en este equipo'
  if (ms < 0.4 * BUDGET) return 'Va sobrado'
  return ms < 0.7 * BUDGET ? 'Va justo' : 'No llega a tiempo'
}
/**
 * Definido es el que más se parece al original. Nítido queda a gusto de cada uno.
 * Con Lossless Scaling, Fluido también mejora las pantallas que ya reparten bien los fotogramas.
 */
export function advice(m: Measured, generates = false): Pick<Settings, 'smooth' | 'scale'> {
  const lines = m.costs.find((c) => c.mode === 'lines')?.ms ?? Infinity
  return { smooth: generates || (!!m.hz && !even(m.hz)), scale: lines < 0.4 * BUDGET ? 'lines' : 'off' }
}
