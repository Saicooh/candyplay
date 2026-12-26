import { test } from 'node:test'
import assert from 'node:assert/strict'
import { locales } from './texts.mjs'
import { basename, dayName, dirname, hour } from '../src/lib/format.ts'
import { speak } from '../src/lib/i18n.ts'
import { byFolder, group, indexFiles, nextEpisode, search } from '../src/lib/series.ts'
import { indexTitles, key, sortByName } from '../src/lib/titles.ts'

const file = (id, title, episode, extra) => ({
  id,
  title,
  episode,
  season: 1,
  folder: 1,
  path: `D:/Vídeos/${title} - ${episode}.mkv`,
  watched: false,
  missing: false,
  unsure: false,
  played: 0,
  reviewed: 0,
  duration: 100,
  position: 0,
  ...extra,
})

test('Se conservan las colisiones de títulos y el orden al limitar sugerencias', () => {
  const all = group([file(1, 'Árbol', 1), file(2, 'Arbol', 2, { played: 7 }), file(3, 'Árbol 2', 1)])
  const names = indexTitles(all, () => ['Pino', 'Verde'])
  assert.equal(names.exact('arbol'), all[0])
  assert.equal(names.exact('arbol', 'Arbol'), all[1])
  assert.equal(names.mergeTarget('Ár-bol', 'Arbol'), all[1])
  assert.equal(names.mergeTarget('¿?', 'Arbol'), undefined)
  assert.equal(names.exact('pino'), undefined)
  assert.deepEqual(names.matching(key('Árbol'), 2), all.slice(0, 2))
  assert.deepEqual(names.matching('verde'), all)
  assert.deepEqual(names.matching('pinoverde'), [])
})

test('El orden por título conserva números, acentos y reglas de cada idioma', () => {
  const list = group(
    ['Serie 10', 'Serie 2', 'Nube', 'Ñandú', 'árbol'].map((title, i) => file(i, title, 1)),
  )
  for (const locale of ['es-CL', 'en-US']) {
    const expected = [...list].sort((a, b) => a.title.localeCompare(b.title, locale, { numeric: true }))
    assert.deepEqual(sortByName([...list], locale), expected)
  }
})

test('Las rutas ocultas reaparecen al escribir, borrar o cambiar los alias', () => {
  const a = file(1, 'Sol', 1)
  const b = file(2, 'Sol', 2, { path: 'D:\\Órbita\\Solar.mkv' })
  const c = file(3, 'Luna', 1, { unsure: true, path: 'D:/Órbita/Solamente.mkv' })
  const all = group([a, b, c])
  const paths = indexFiles([a, b, c], all)
  const names = indexTitles(all)
  const lookup = (q, titles = names) => search(titles, paths, q).files.map((m) => m.id)
  assert.deepEqual(lookup('sol'), [1, 3])
  assert.deepEqual(lookup('sola'), [2, 3])
  assert.deepEqual(lookup('solar'), [2])
  assert.deepEqual(lookup('sola'), [2, 3])
  assert.deepEqual(lookup('orbita'), [2, 3])
  assert.deepEqual(
    lookup(
      'orbita',
      indexTitles(all, () => ['Órbita']),
    ),
    [3],
  )
  assert.deepEqual(lookup('orbita'), [2, 3])
  assert.deepEqual(lookup('orbitasol'), [])
  assert.deepEqual(lookup(' ¿? '), [])
  assert.deepEqual(lookup('mkv'), [1, 2, 3])
})

test('Las carpetas conservan sus versiones, el estado local y los episodios perdidos', () => {
  const a = file(1, 'A', 1, { folder: 2, missing: true })
  const b = file(2, 'A', 1, { folder: 3, watched: true })
  const c = file(3, 'A', 1, { folder: 2, played: 5 })
  const items = [a, b, c, file(4, 'B', 1, { folder: null }), file(5, 'C', 1, { unsure: true })]
  const folders = byFolder(items)
  assert.deepEqual([...folders.keys()], [2, 3])
  assert.deepEqual(group(folders.get(2)), group([a, c]))
  assert.equal(group(folders.get(3))[0].status, 'finished')
  assert.equal(group(folders.get(2))[0].current.id, c.id)
  assert.equal(items.length, 5)
})

test('El siguiente respeta los saltos, desempata por id y no reordena la entrada', () => {
  const start = file(1, 'A', 2)
  const after = file(2, 'A', 1, { season: 2 })
  const missing = file(3, 'A', 4, { missing: true })
  const list = [after, file(5, 'A', 6, { missing: true }), missing, file(4, 'A', 1, { season: 0 })]
  assert.deepEqual(
    nextEpisode(list, start, (e) => !e.missing),
    { media: after, gap: 'Falta el episodio 4' },
  )
  const first = file(6, 'A', 3)
  list.push(file(7, 'A', 3), first)
  assert.equal(nextEpisode(list, start).media, first)
  assert.deepEqual(
    list.map((m) => m.id),
    [2, 5, 3, 4, 7, 6],
  )
})

test('Las rutas mixtas y las carpetas sin nombre de archivo conservan su formato', () => {
  for (const path of ['a.mkv', 'D:/a\\b.mkv', '\\\\red\\serie\\1.mkv', 'D:/temp/', '/', '']) {
    const base = path.split(/[/\\]/).pop() || path
    assert.equal(basename(path), base)
    assert.equal(dirname(path), path.slice(0, Math.max(0, path.length - base.length - 1)))
  }
})

test('El historial usa el idioma activo y mantiene el año cuando corresponde', () => {
  const now = new Date(2026, 11, 24, 14).getTime()
  try {
    for (const locale of ['es-CL', 'en-US', 'es-MX']) {
      speak(locale.slice(0, 2), locales, [locale])
      for (const days of [2, 12, 370]) {
        const date = new Date(now - days * 86400000)
        const options = days === 2 ? { weekday: 'long' } : { day: 'numeric', month: 'long' }
        if (days === 370) options.year = 'numeric'
        const label = date.toLocaleDateString(locale, options)
        assert.equal(dayName(date.getTime(), now), label[0].toUpperCase() + label.slice(1))
        const time = {
          hour: locale.startsWith('es') ? '2-digit' : 'numeric',
          minute: '2-digit',
          hour12: locale.startsWith('es') ? false : undefined,
        }
        assert.equal(hour(date.getTime()), date.toLocaleTimeString(locale, time))
      }
    }
  } finally {
    speak('es', locales)
  }
})
