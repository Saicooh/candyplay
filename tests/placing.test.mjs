import { test } from 'node:test'
import assert from 'node:assert/strict'
import './texts.mjs'
import { place, repeated } from '../src/lib/placing.ts'
import { unwatched } from '../src/lib/series.ts'

const file = (id, name, season, episode, extra) => ({
  id,
  path: 'D:\\Sin clasificar\\' + name,
  season,
  episode,
  ...extra,
})
const numbers = (files) => files.map((f) => [f.id, f.season, f.episode])

test('Al identificar varios se respetan los números del nombre, también entre temporadas', () => {
  const files = [file(1, 'T02E01.mkv', 2, 1), file(2, 'T01E10.mkv', 1, 10), file(3, 'T01E9.mkv', 1, 9)]
  assert.deepEqual(numbers(place(files)), [
    [3, 1, 9],
    [2, 1, 10],
    [1, 2, 1],
  ])
})

test('Los archivos sin número propio se numeran en el orden natural de sus nombres', () => {
  const files = [file(1, 'parte 10.mkv', 1, 1), file(2, 'parte 2.mkv', 1, 1), file(3, 'final.mkv', 1, 1)]
  assert.deepEqual(numbers(place(files)), [
    [3, 1, 1],
    [2, 1, 2],
    [1, 1, 3],
  ])
})

test('Se avisa de los episodios repetidos, pero no de los que perdieron su archivo', () => {
  const series = { items: [file(8, 'a', 1, 1), file(9, 'b', 1, 2, { missing: true })] }
  const placed = [file(1, 'x', 1, 1), file(2, 'y', 1, 2), file(3, 'z', 1, 3), file(4, 'w', 1, 3)]
  assert.deepEqual([...repeated(placed, series)], [1, 4])
  assert.deepEqual([...repeated(placed)], [4])
})

test('Marcar hasta un episodio cuenta solo los pendientes de esa temporada', () => {
  const items = [
    file(1, 'a', 1, 1, { watched: true }),
    file(2, 'b', 1, 2),
    file(3, 'c', 1, 3),
    file(4, 'd', 1, 4),
    file(5, 'e', 2, 1),
  ]
  assert.deepEqual(
    unwatched(items, items[2]).map((m) => m.id),
    [2, 3],
  )
})
