import assert from 'node:assert/strict'
import { test } from 'node:test'
import { compareLists, seasons, changesFor, localMatches } from '../src/lib/compare.ts'
import { following, episodeAlert } from '../src/lib/alerts.ts'
import { suggestParts } from '../src/lib/parts.ts'
import { readSettings } from '../src/lib/settings.ts'

const items = Array.from({ length: 30 }, (_, i) => ({
  id: i + 1,
  title: 'Serie',
  season: 1,
  episode: i + 1,
  watched: i < 3,
  position: i === 3 ? 21 : 0,
}))
const library = seasons([{ title: 'Serie', items }], () => ({
  selection: { source: 'anilist', id: 21 },
  linkedId: 21,
  malId: 20,
  episodes: 30,
}))
const mal = { title: 'Serie', status: 'watching', progress: 7, id: 20, malId: 20, total: 30 }
const ani = { ...mal, id: 21, progress: 5 }
test('Tres progresos, una elección explícita, sin borrar la reproducción a medias', async () => {
  const { rows, skipped } = await compareLists(library, [mal], [ani], assert.fail)
  assert.equal(skipped.length, 0)
  assert.equal(rows.length, 1)
  const [r] = rows
  assert.equal(r.selected, false)
  assert.equal(r.source, 'mal')
  assert.deepEqual(
    changesFor(r).incoming.map((m) => m.episode),
    [5, 6, 7],
  )
  assert.deepEqual(
    changesFor(r).remote.map((m) => m.provider),
    ['anilist'],
  )
  assert.deepEqual(changesFor({ ...r, importOnly: true }).remote, [])
  r.source = 'local'
  assert.equal(changesFor(r).lower, true)
  assert.equal(changesFor(r).remote.length, 2)
  r.source = 'anilist'
  assert.equal(changesFor(r).remote[0].after.progress, 5)
})
test('Con una cuenta se puede importar o actualizar solo esa cuenta', async () => {
  const { rows } = await compareLists(library, null, [ani], assert.fail)
  assert.equal(changesFor(rows[0]).incoming.length, 1)
  rows[0].source = 'local'
  assert.equal(changesFor(rows[0]).remote[0].provider, 'anilist')
  assert.equal(changesFor(rows[0]).remote.length, 1)
  assert.equal(readSettings(null).manualSync, false)
})
test('Se mantienen las equivalencias para series de una sola lista', async () => {
  const { rows } = await compareLists([], [mal], [], async () => ({
    media: [{ id: 21, idMal: 20, episodes: 30 }],
    pageInfo: { hasNextPage: false },
  }))
  assert.equal(changesFor(rows[0]).remote[0].mediaId, 21)
  assert.equal(changesFor(rows[0]).remote[0].after.progress, 7)
})
test('No importar en varias temporadas con la misma ficha ni inferir por título', async () => {
  const { rows } = await compareLists([...library, ...library], [mal], [ani], assert.fail)
  assert.equal(rows.length, 0)
  assert.deepEqual(
    seasons([{ title: 'Serie', items }], () => ({
      selection: { source: 'anilist', id: 22 },
      linkedId: 21,
    })),
    [],
  )
})
test('Se descarta la comparación si cambió la ficha o el avance local', async () => {
  const {
    rows: [row],
  } = await compareLists(library, [mal], [ani], assert.fail)
  assert.equal(localMatches(row, library), true)
  assert.equal(localMatches(row, [{ ...library[0], anilist: 22 }]), false)
  const watched = items.map((m) => (m.episode === 4 ? { ...m, watched: true } : m))
  assert.equal(localMatches(row, [{ ...library[0], items: watched }]), false)
})
test('Los avisos siguen el próximo episodio sin contar una temporada pausada', () => {
  const next = following({ items: items.slice(0, 3) }, () => false)
  assert.equal(next.episode, 4)
  assert.equal(
    following({ items }, () => false),
    undefined,
  )
  assert.equal(
    following({ items: items.slice(0, 3), status: 'paused' }, () => false),
    undefined,
  )
  const card = { nextAiringEpisode: { episode: 4, airingAt: 1000 } }
  assert.equal(episodeAlert(4, null, card, 990000), 'soon')
  assert.equal(episodeAlert(4, null, card, 1000000), 'aired')
  assert.equal(episodeAlert(4, {}, card, 1000000), 'ready')
  assert.equal(episodeAlert(5, null, card, 1000000), undefined)
})
const node = (id, episodes) => ({
  id,
  episodes,
  type: 'ANIME',
  format: 'TV',
  title: { romaji: 'Part ' + id },
  isAdult: false,
})
const chain = [node(1, 11), node(2, 12), node(3, 12)]
const detail = async (id) => ({
  ...chain[id - 1],
  relations: {
    edges: [
      { relationType: 'SEQUEL', node: chain[id] },
      { relationType: 'PREQUEL', node: chain[id - 2] },
    ],
  },
})
test('Los episodios absolutos se distribuyen por partes aunque falten archivos', async () => {
  const parts = await suggestParts(
    items.filter((m) => m.episode !== 12),
    1,
    detail,
  )
  assert.deepEqual(
    parts.map((p) => [p.start, p.season, p.count]),
    [
      [1, 1, 11],
      [12, 2, 11],
      [24, 3, 7],
    ],
  )
  const second = await suggestParts(
    items.slice(11, 23).map((m) => ({ ...m, season: 2 })),
    2,
    detail,
  )
  assert.equal(second[0].start, 12)
})
test('No se propone un cambio si hay dos secuelas o falta un total', async () => {
  assert.deepEqual(
    await suggestParts(items, 1, async () => ({
      ...chain[0],
      relations: { edges: chain.slice(1).map((node) => ({ relationType: 'SEQUEL', node })) },
    })),
    [],
  )
  assert.deepEqual(await suggestParts(items, 1, async () => node(1, null)), [])
})
