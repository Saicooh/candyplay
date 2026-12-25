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

const percent = { min: 0, max: 100, step: 5, unit: ' %' }
export const tuning: Record<string, Option[]> = {
  fsr: [
    { id: 'sharpness', name: 'Nitidez', value: 90, ...percent },
    {
      id: 'denoise',
      name: 'No enfocar el ruido',
      note: 'Evita marcar el grano y los restos de compresión.',
      value: true,
    },
    {
      id: 'halos',
      name: 'Evitar halos',
      note: 'Quita los bordes claros junto a las líneas.',
      value: true,
    },
    {
      id: 'limit',
      name: 'Ampliación máxima',
      note: 'AMD recomienda 2×. El resto lo amplía mpv.',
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
      name: 'Procesar solo el brillo',
      note: 'Más rápido. El color lo amplía mpv.',
      value: false,
      extra: true,
    },
    {
      id: 'flat',
      name: 'Simplificar las zonas lisas',
      note: 'Más rápido, con los degradados algo más suaves.',
      value: false,
      extra: true,
    },
    {
      id: 'green',
      name: 'Medir el brillo por el verde',
      note: 'Más rápido, pero peor en líneas rojas o azules.',
      value: false,
      extra: true,
    },
    {
      id: 'fast',
      name: 'Cálculo aproximado',
      note: 'Más rápido y casi sin diferencias.',
      value: true,
      extra: true,
    },
  ],
  nis: [{ id: 'sharpness', name: 'Nitidez', value: 25, ...percent }],
  sgsr: [
    { id: 'sharpness', name: 'Nitidez', value: 100, ...percent },
    {
      id: 'threshold',
      name: 'Umbral de los bordes',
      note: 'Más bajo enfoca más detalles, y también más ruido.',
      value: 4,
      min: 1,
      max: 16,
      step: 1,
      unit: '',
    },
    {
      id: 'direction',
      name: 'Seguir la dirección de los bordes',
      note: 'Sin esto va más rápido, con peores líneas.',
      value: true,
    },
  ],
  anime4k: [
    {
      id: 'mode',
      name: 'Modo',
      note: 'A repara líneas borrosas, B retoca menos y C es para vídeos muy limpios que se amplían. Los dobles rinden mejor a partir de 2×.',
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
      name: 'Tamaño de la red',
      note: 'Cada paso pide más a la tarjeta gráfica.',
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
      name: 'Modelo',
      note: 'LSFG 4 es el más reciente.',
      value: '4',
      choices: [
        ['4', 'LSFG 4'],
        ['3.1', 'LSFG 3.1'],
        ['light', 'LSFG 3.1 ligero'],
      ],
    },
    {
      id: 'frames',
      name: 'Imágenes por fotograma',
      value: 'display',
      choices: [
        ['display', 'Las que pida la pantalla'],
        ['2', '2×'],
        ['3', '3×'],
        ['4', '4×'],
      ],
      extra: true,
    },
    {
      id: 'flow',
      name: 'Análisis del movimiento',
      note: 'Más bajo pide menos a la tarjeta gráfica.',
      value: 'auto',
      choices: [
        ['auto', 'Automático'],
        ['100', '100 %'],
        ['75', '75 %'],
        ['50', '50 %'],
        ['25', '25 %'],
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
