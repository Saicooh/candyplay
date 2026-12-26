import { t } from './i18n.ts'

/**
 * Opciones de los escaladores y de Lossless Scaling. Ajustes y el reproductor las dibujan a partir de esta lista.
 * El guion del reproductor las convierte en parámetros de cada archivo de `player/shaders`.
 */
type Common = {
  id: string
  name: string
  note?: string
  /** En Ajustes queda dentro de «Más opciones». */
  extra?: true
}
export type Toggle = Common & { value: boolean }
export type Amount = Common & { value: number; min: number; max: number; step: number; unit: string }
export type Choice = Common & { value: string; choices: [value: string, name: string][] }
export type Option = Toggle | Amount | Choice
export type Value = Option['value']
/** Lo elegido para cada escalador, por su identificador. */
export type Tune = Record<string, Record<string, Value>>

const percent = (n: number | string) => t('settings.percent', { n })
const range = { min: 0, max: 100, step: 5, unit: percent('') }
export const tuning: Record<string, Option[]> = {
  fsr: [
    { id: 'sharpness', name: t('tuning.sharpness'), value: 90, ...range },
    {
      id: 'denoise',
      name: t('tuning.denoise'),
      note: t('tuning.denoiseNote'),
      value: true,
    },
    {
      id: 'halos',
      name: t('tuning.halos'),
      note: t('tuning.halosNote'),
      value: true,
    },
    {
      id: 'limit',
      name: t('tuning.limit'),
      note: t('tuning.limitNote'),
      value: '2',
      choices: [
        ['2', '2×'],
        ['3', '3×'],
        ['4', '4×'],
        ['8', '8×'],
      ],
    },
    {
      id: 'luma',
      name: t('tuning.luma'),
      note: t('tuning.lumaNote'),
      value: false,
      extra: true,
    },
    {
      id: 'flat',
      name: t('tuning.flat'),
      note: t('tuning.flatNote'),
      value: false,
      extra: true,
    },
    {
      id: 'green',
      name: t('tuning.green'),
      note: t('tuning.greenNote'),
      value: false,
      extra: true,
    },
    {
      id: 'fast',
      name: t('tuning.fast'),
      note: t('tuning.fastNote'),
      value: true,
      extra: true,
    },
  ],
  nis: [{ id: 'sharpness', name: t('tuning.sharpness'), value: 25, ...range }],
  sgsr: [
    { id: 'sharpness', name: t('tuning.sharpness'), value: 100, ...range },
    {
      id: 'threshold',
      name: t('tuning.threshold'),
      note: t('tuning.thresholdNote'),
      value: 4,
      min: 1,
      max: 16,
      step: 1,
      unit: '',
    },
    {
      id: 'direction',
      name: t('tuning.direction'),
      note: t('tuning.directionNote'),
      value: true,
    },
  ],
  anime4k: [
    {
      id: 'mode',
      name: t('tuning.mode'),
      note: t('tuning.modeNote'),
      value: 'A',
      choices: [
        ['A', 'A'],
        ['B', 'B'],
        ['C', 'C'],
        ['AA', 'A + A'],
        ['BB', 'B + B'],
        ['CA', 'C + A'],
      ],
    },
    {
      id: 'size',
      name: t('tuning.size'),
      note: t('tuning.sizeNote'),
      value: 'M',
      choices: [
        ['M', 'M'],
        ['L', 'L'],
        ['VL', 'VL'],
        ['UL', 'UL'],
      ],
    },
  ],
  lsfg: [
    {
      id: 'model',
      name: t('tuning.model'),
      note: t('tuning.modelNote'),
      value: '4',
      choices: [
        ['4', 'LSFG 4'],
        ['3.1', 'LSFG 3.1'],
        ['light', t('tuning.light')],
      ],
    },
    {
      id: 'frames',
      name: t('tuning.frames'),
      value: 'display',
      choices: [
        ['display', t('tuning.display')],
        ['2', '2×'],
        ['3', '3×'],
        ['4', '4×'],
      ],
      extra: true,
    },
    {
      id: 'flow',
      name: t('tuning.flow'),
      note: t('tuning.flowNote'),
      value: 'auto',
      choices: [
        ['auto', t('tuning.auto')],
        ['100', percent(100)],
        ['75', percent(75)],
        ['50', percent(50)],
        ['25', percent(25)],
      ],
      extra: true,
    },
  ],
}

function allowed(o: Option, value: unknown): value is Value {
  if (typeof value !== typeof o.value) return false
  if ('choices' in o) return o.choices.some(([v]) => v === value)
  return !('min' in o) || (Number(value) >= o.min && Number(value) <= o.max)
}
/** Completa lo guardado con lo recomendado y descarta lo que ya no existe. */
export function readTune(saved?: Tune): Tune {
  return Object.fromEntries(
    Object.entries(tuning).map(([engine, options]) => [
      engine,
      Object.fromEntries(
        options.map((o) => {
          const value = saved?.[engine]?.[o.id]
          return [o.id, allowed(o, value) ? value : o.value]
        }),
      ),
    ]),
  )
}
export const recommended = (engine: string) => readTune()[engine]
