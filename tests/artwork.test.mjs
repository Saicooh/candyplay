import test from 'node:test'
import assert from 'node:assert/strict'
import { locales } from './texts.mjs'
import { frameAllowed, genre, identity, safeTotal } from '../src/lib/artwork.ts'
import { speak } from '../src/lib/i18n.ts'
import { find, group } from '../src/lib/series.ts'
import { readSettings } from '../src/lib/settings.ts'
const episode = {
  id: 90,
  title: 'Serie local',
  season: 1,
  episode: 9,
  watched: false,
  position: 0,
  played: 0,
  missing: false,
  path: '09.mkv',
  unsure: false,
}
test('Un episodio suelto nunca se convierte en el total de una temporada', () => {
  assert.equal(safeTotal(0, null, [episode]), 0)
  assert.equal(safeTotal(0, 13, [episode]), 13)
  assert.equal(safeTotal(0, 8, [episode]), 0)
  assert.equal(safeTotal(14, 13, [episode]), 14)
})
test('Alias descargados, sin lista de diseños para series reales', () => {
  const items = [episode]
  const series = group(items)
  assert.equal(find(series, items, 'hoshi', () => ['Hoshi no ko', '星の子']).series.length, 1)
  assert.equal(find(series, items, '星の子', () => ['Hoshi no ko', '星の子']).series.length, 1)
  assert.equal(find(series, items, '星の子').series.length, 0)
  assert.equal(identity(episode), identity({ ...episode, title: 'SERIE LOCAL' }))
  assert.notEqual(identity(episode), identity({ ...episode, season: 2 }))
})
test('Ocultar spoilers impide pedir fotogramas incluso si hay caché', () => {
  assert.equal(frameAllowed(episode, 'local', true, false), false)
  assert.equal(frameAllowed(episode, 'local', true, true), true)
  assert.equal(frameAllowed({ ...episode, position: 6 }, 'local', true, false), true)
  assert.equal(frameAllowed({ ...episode, watched: true }, 'local', true, false), true)
  assert.equal(frameAllowed({ ...episode, missing: true }, 'always', false, true), false)
  assert.equal(frameAllowed(episode, 'never', false, true), false)
  assert.equal(frameAllowed({ ...episode, id: -1 }, 'always', false, true), false)
})
test('Los géneros se leen en el idioma actual, aunque se guardaran en español', () => {
  assert.deepEqual(['Sci-Fi', 'Vida cotidiana', 'Isekai'].map(genre), [
    'Ciencia ficción',
    'Vida cotidiana',
    'Isekai',
  ])
  speak('en', locales)
  assert.deepEqual(['Sci-Fi', 'Vida cotidiana', 'Isekai'].map(genre), [
    'Sci-fi',
    'Slice of life',
    'Isekai',
  ])
  speak('es', locales)
})
test('Las preferencias anteriores se conservan al añadir las fichas', () => {
  assert.equal(readSettings('{"theme":"light"}').metadata, true)
  assert.equal(readSettings('{"metadata":false}').metadata, false)
})
