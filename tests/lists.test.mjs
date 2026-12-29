import assert from 'node:assert/strict'
import { test } from 'node:test'
import { combine, candidates, draw, episodeAt, listPosters, maximum } from '../src/lib/lists.ts'

test('Solo se combinan cuentas mediante el identificador de MyAnimeList', () => {
  const entry = (id, malId) => ({ id, malId, title: 'Serie', score: 0 })
  const rows = combine([
    { provider: 'anilist', scale: 'POINT_100', entries: [entry(42, null), entry(7, 42)] },
    { provider: 'mal', scale: 'POINT_10', entries: [entry(42, 42), entry(7, 7)] },
  ])
  assert.deepEqual(
    rows.map((r) => r.card.id),
    [7, 'mal:7', 42],
  )
  assert.deepEqual(
    rows.map((r) => r.accounts.length),
    [2, 1, 1],
  )
  assert.deepEqual(
    rows[0].accounts.map((a) => maximum(a.scale)),
    [10, 100],
  )
})

test('La cuadrícula prefiere las portadas grandes y las filas usan la miniatura de la misma cuenta', () => {
  const mal = { provider: 'mal', entries: [{ id: 1, cover: 'mal-large', thumbnail: 'mal-medium' }] }
  const ani = {
    provider: 'anilist',
    entries: [{ id: 2, malId: 1, cover: 'ani-xl', thumbnail: 'ani-large' }],
  }
  const [both] = combine([ani, mal])
  assert.equal(both.card.coverImage.extraLarge, 'ani-xl')
  assert.deepEqual(listPosters(both, false), ['ani-xl', 'mal-large', 'mal-medium', 'ani-large'])
  assert.equal(listPosters(both, true)[0], 'ani-large')
  assert.deepEqual(listPosters(combine([ani])[0], false), ['ani-xl', 'ani-large'])
  assert.deepEqual(listPosters(combine([mal])[0], true), ['mal-medium', 'mal-large'])

  // Some AniList titles only have one file, even when both sizes are requested.
  for (const cover of ['ani-large', null]) {
    ani.entries[0].cover = cover
    const [row] = combine([ani, mal])
    assert.equal(row.card.coverImage.extraLarge, 'mal-large')
    assert.equal(listPosters(row, true)[0], 'mal-medium')
    assert.deepEqual(listPosters(combine([ani])[0], false), ['ani-large'])
  }
  ani.entries[0].thumbnail = null
  assert.deepEqual(listPosters(combine([ani])[0], false), [])
})

test('El calendario exige el episodio exacto de la temporada vinculada', () => {
  const items = [
    { season: 1, episode: 9 },
    { season: 2, episode: 8 },
    { season: 2, episode: 10 },
  ]
  const local = { series: { items }, episode: items[1] }
  assert.equal(episodeAt(local, 9), undefined)
  assert.equal(episodeAt(local, 10), items[2])
  assert.equal(episodeAt(undefined, 1), undefined)
})

test('La ruleta excluye series pausadas, archivos inaccesibles y pendientes sin inicio', () => {
  const item = (status, episode, fields) => ({ status, current: { season: 1, episode, ...fields } })
  const list = [
    item('pending', 1),
    item('watching', 3),
    item('pending', 2),
    item('paused', 1),
    item('pending', 1, { missing: true }),
    item('finished', 1),
    item('watching', 2, { watched: true }),
  ]
  const pool = (mode) => candidates(list, (m) => m.missing, mode)
  assert.deepEqual(pool('all'), [list[0].current, list[1].current])
  assert.deepEqual(pool('pending'), [list[0].current])
  assert.deepEqual(pool('watching'), [list[1].current])
  const all = Array.from({ length: 20 }, (_, i) => i)
  const sample = draw(all, () => 0.999)
  assert.equal(sample[0], 19)
  assert.equal(new Set(sample).size, 8)
  assert.equal(all[0], 0)
  assert.deepEqual(draw([]), [])
  assert.deepEqual(draw([42]), [42])
})
