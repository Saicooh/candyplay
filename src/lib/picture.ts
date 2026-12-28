import { t } from './i18n.ts'
import type { Settings } from './settings.ts'

export const scales: Record<string, string> = {
  off: t('scales.off'),
  lines: t('scales.lines'),
  sharp: t('scales.sharp'),
  fsr: 'FSR',
  nis: 'NIS',
  sgsr: 'SGSR',
  anime4k: 'Anime4K',
}
export const scaleNotes: Record<string, string> = {
  off: t('scales.notes.off'),
  lines: t('scales.notes.lines'),
  sharp: t('scales.notes.sharp'),
  fsr: t('scales.notes.fsr'),
  nis: t('scales.notes.nis'),
  sgsr: t('scales.notes.sgsr'),
  anime4k: t('scales.notes.anime4k'),
}
export type Screen = { cards: string; width: number; height: number; hz: number }
export type Lossless = { installed: boolean; supported: boolean }
/** GPU time per frame in milliseconds, or null if the model failed. */
export type Cost = { mode: string; ms: number | null }
export type Measured = Screen & { costs: Cost[] }

const FPS = 24000 / 1001
export const BUDGET = 1000 / FPS
/** Windows can report 239.96 Hz as 239 Hz. */
const nominal = (hz: number) => ((hz + 1) % 12 ? hz : hz + 1)

export function even(hz: number) {
  const each = nominal(hz) / 24
  return Math.abs(each - Math.round(each)) < 0.01
}
export const describe = (s: Screen) =>
  `${s.cards || t('scales.unknownCard')} · ${s.width} × ${s.height}` +
  (s.hz ? ` · ${nominal(s.hz)} Hz` : '')
export const sameScreen = (a: Screen, b: Screen) =>
  a.cards === b.cards && a.width === b.width && a.height === b.height && a.hz === b.hz

export function room({ ms }: Cost) {
  if (ms === null) return t('scales.room.broken')
  if (ms < 0.4 * BUDGET) return t('scales.room.ample')
  return t(ms < 0.7 * BUDGET ? 'scales.room.tight' : 'scales.room.slow')
}

export function advice(m: Measured, generates = false): Pick<Settings, 'smooth' | 'scale'> {
  const lines = m.costs.find((c) => c.mode === 'lines')?.ms ?? Infinity
  return { smooth: generates || (!!m.hz && !even(m.hz)), scale: lines < 0.4 * BUDGET ? 'lines' : 'off' }
}
