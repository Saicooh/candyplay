import assert from 'node:assert/strict'
import { test } from 'node:test'
import { countStates, ranked, summarize, watchedMinutes } from '../src/lib/stats.ts'

const entry = (values) => ({
  status: 'finished',
  progress: 12,
  minutes: 24,
  score: 0,
  year: 2020,
  genres: [],
  ...values,
})
const values = (bars) => bars.filter((b) => b.n).map((b) => [b.value, b.n])

test('Las notas se reparten según la escala de cada cuenta', () => {
  const scores = (scale, list) =>
    summarize(
      list.map((score) => entry({ score })),
      scale,
    ).scores
  assert.deepEqual(values(scores('POINT_10', [10, 8, 8, 0])), [
    [8, 2],
    [10, 1],
  ])
  assert.deepEqual(values(scores('POINT_10_DECIMAL', [8.4, 8.5, 0.3])), [
    [1, 1],
    [8, 1],
    [9, 1],
  ])
  assert.deepEqual(values(scores('POINT_100', [100, 84, 3])), [
    [10, 1],
    [80, 1],
    [100, 1],
  ])
  assert.equal(scores('POINT_5', [4]).length, 5)
  assert.equal(scores('POINT_3', [3]).length, 3)
  assert.deepEqual(scores('POINT_10', [0]), [])
})

test('La nota media y el tiempo omiten lo que no tiene datos', () => {
  const stats = summarize(
    [entry({ score: 9 }), entry({ score: 6, minutes: null }), entry({ progress: 0 })],
    'POINT_10',
  )
  assert.equal(stats.average, 7.5)
  assert.equal(stats.episodes, 24)
  assert.equal(stats.minutes, 288)
  assert.equal(summarize([], 'POINT_10').average, 0)
})

test('Los años y géneros cuentan solo series empezadas y los años no dejan huecos', () => {
  const { years, genres } = summarize(
    [
      entry({ year: 2018, genres: ['Action', 'School'] }),
      entry({ year: 2021, genres: ['Action', 'Drama'] }),
      entry({ year: null, genres: undefined }),
      entry({ year: 1990, genres: ['Drama'], progress: 0 }),
    ],
    'POINT_10',
  )
  assert.deepEqual(
    years.map((y) => [y.value, y.n]),
    [
      [2018, 1],
      [2019, 0],
      [2020, 0],
      [2021, 1],
    ],
  )
  assert.deepEqual(genres, [
    { name: 'Action', n: 2 },
    { name: 'Drama', n: 1 },
  ])
})

test('La clasificación omite entradas sin valor y conserva el orden en los empates', () => {
  const items = [1, 2, 3, 4].map((id) => ({ entry: entry({ id, score: [8, 0, 9, 8][id - 1] }) }))
  assert.deepEqual(
    ranked(items, (e) => e.score).map((i) => i.entry.id),
    [3, 1, 4],
  )
  assert.deepEqual(ranked([{ entry: entry({ minutes: null }) }], watchedMinutes), [])
  assert.deepEqual(
    countStates(['pending', 'finished', 'pending']).filter((c) => c.n),
    [
      { status: 'finished', n: 1 },
      { status: 'pending', n: 2 },
    ],
  )
})
