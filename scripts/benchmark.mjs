// node --experimental-strip-types scripts/benchmark.mjs [ruta a otra copia de Candyplay]
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { performance } from 'node:perf_hooks'

const source = (file) => import(pathToFileURL(resolve(process.argv[2] ?? '.', 'src/lib', file)))
const { group, byFolder, find, search, indexFiles } = await source('series.ts')
const { indexTitles, key, sortByName } = await source('titles.ts')
const { dayName, hour } = await source('format.ts')

const folders = Array.from({ length: 500 }, (_, i) => i + 1)
const items = Array.from({ length: 24000 }, (_, i) => {
  const series = Math.floor(i / 12)
  const title = `Colección ${(series * 719) % 2000}`
  const episode = (i % 12) + 1
  return {
    title,
    episode,
    season: 1,
    id: i + 1,
    folder: folders[series % folders.length],
    path: `D:/Vídeos/${title}/Temporada 1/[Grupo] ${title} - ${episode} [1080p].mkv`,
    duration: 1440,
    position: 0,
    watched: episode < 5,
    played: episode === 4 ? i : 0,
    reviewed: 0,
    missing: false,
    unsure: false,
  }
})
const all = group(items)
const episodes = all.flatMap((s) => s.items)
const queries = ['c', 'co', 'col', 'colección 1', 'colección 18', 'colección 182', 'colección 1827']
const names = Array.from({ length: 64 }, (_, i) => all[(i * 313) % all.length].title)
const now = new Date(2026, 11, 24, 10).getTime()
const times = Array.from({ length: 60 }, (_, i) => now - i * 43200000)

// Mismo trabajo por muestra, con una pasada de calentamiento y siete mediciones.
function measure(label, run) {
  const expected = run()
  const samples = Array.from({ length: 7 }, () => {
    const start = performance.now()
    const value = run()
    const elapsed = performance.now() - start
    if (value !== expected) throw new Error(label)
    return elapsed
  })
  const median = samples.sort((a, b) => a - b)[3]
  console.log(`${label.padEnd(45)} ${median.toFixed(4)} ms  (${expected})`)
}

console.log(
  `${process.version} · ${items.length} archivos · ${all.length} series · ${folders.length} carpetas`,
)
measure('Agrupar episodios', () => group(items).length)
measure('Agrupar todas las carpetas', () => {
  const buckets = byFolder?.(items)
  return folders.reduce(
    (n, id) => n + group(buckets?.get(id) ?? items.filter((m) => m.folder === id)).length,
    0,
  )
})
measure('Ordenar por nombre', () => {
  const list = sortByName
    ? sortByName([...all], 'es')
    : [...all].sort((a, b) => a.title.localeCompare(b.title, 'es', { numeric: true }))
  return list[0].title
})
measure('Fechas y horas de 60 filas', () =>
  times.reduce((n, t) => n + dayName(t, now).length + hour(t).length, 0),
)
const titles = indexTitles?.(all)
const paths = indexFiles?.(episodes, all)
if (titles) measure('Crear índice de títulos', () => indexTitles(all).exact(key(names[0])).title)
measure('64 consultas exactas de título', () => {
  let count = 0
  for (const name of names) {
    const q = key(name)
    const found = titles ? titles.exact(q) : all.find((s) => key(s.title) === q)
    count += found.current.id
  }
  return count
})
// El diálogo de renombrado descarta la propia serie y busca posibles uniones.
function checkNames(index) {
  const except = all[1].title
  let count = 0
  for (const name of names) {
    const found = index
      ? index.mergeTarget(name, except)
      : all.find((s) => s.title !== except && key(name) && key(s.title) === key(name))
    if (found) count += found.current.id
  }
  return count
}
measure('64 comprobaciones al renombrar', () => checkNames(titles))
if (titles) measure('Las 64, incluida la creación del índice', () => checkNames(indexTitles(all)))
function type(names, files) {
  let count = 0
  for (const q of queries) {
    const result = names ? search(names, files, q) : find(all, episodes, q)
    count += result.series.length + result.files.length
  }
  return count
}
measure('7 búsquedas, incluida la preparación', () =>
  type(indexTitles?.(all), indexFiles?.(episodes, all)),
)
measure('7 búsquedas con la biblioteca ya preparada', () => type(titles, paths))
