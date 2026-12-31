import assert from 'node:assert/strict'
import { test } from 'node:test'
import { identity } from '../src/lib/artwork.ts'
import { compareLists, seasons, changesFor, localMatches, advances } from '../src/lib/compare.ts'
import { following, episodeAlert, latestReleases, sequelOf } from '../src/lib/alerts.ts'
import {
  mainRemaining,
  moveLabels,
  readLabels,
  setLabel,
  pick,
  afterExtras,
} from '../src/lib/episodeTags.ts'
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
test('Nunca se propone sustituir una repetición por la primera vuelta, ni con el mismo avance', async () => {
  const again = { ...mal, status: 'rewatching', progress: 2 }
  assert.deepEqual(await compareLists([], [again], [], assert.fail), {
    rows: [],
    skipped: ['Serie'],
  })
  assert.deepEqual(await compareLists([], [], [{ ...ani, status: 'rewatching' }], assert.fail), {
    rows: [],
    skipped: ['Serie'],
  })
  for (const local of [[], library]) {
    for (const other of [
      { ...ani, progress: 30, status: 'finished' },
      { ...ani, progress: 2 },
    ]) {
      const result = await compareLists(local, [again], [other], assert.fail)
      assert.deepEqual(result, { rows: [], skipped: ['Serie'] })
    }
  }
  for (const other of [null, []]) {
    const result = await compareLists(library, [again], other, assert.fail)
    assert.deepEqual(result, { rows: [], skipped: ['Serie'] })
  }
  const result = await compareLists(library, [again], [{ ...ani, status: 'rewatching' }], assert.fail)
  assert.equal(result.rows.length, 1)
  assert.equal(result.rows[0].values.local, undefined)
  const { incoming, remote } = changesFor(result.rows[0])
  assert.deepEqual(incoming, [])
  assert.equal(remote[0].after.status, 'rewatching')
  assert.equal(remote[0].after.progress, 5)
})
test('Las correcciones sobreviven a una guía nueva y afectan al contador, filtro y reproducción', () => {
  const files = items.slice(2, 8)
  const base = { 4: 'filler', 5: 'recap', 6: 'mixed', 7: 'filler' }
  const key = 'serie/1'
  assert.equal(mainRemaining(files, base), 2)
  let labels = readLabels(null)
  labels = setLabel(labels, key, 4, 'main')
  labels = setLabel(labels, key, 6, 'filler')
  labels = setLabel(labels, key, 7, 'mixed')
  labels = readLabels(JSON.stringify([...labels]))
  assert.equal(labels.has('serie/2'), false)
  const tags = { ...base, ...labels.get(key) }
  assert.equal(mainRemaining(files, tags), 3)
  assert.deepEqual(
    pick(files, tags, 'main').map((m) => m.episode),
    [3, 4, 7, 8],
  )
  assert.equal(
    afterExtras(
      files,
      files[1],
      (n) => tags[n],
      () => true,
    ).episode,
    7,
  )
  labels = setLabel(labels, key, 4)
  assert.equal(mainRemaining(files, { ...base, ...labels.get(key) }), 2)
  assert.equal(readLabels('not json').size, 0)
  assert.equal(readLabels('[["bad",{"4":"film"}]]').size, 0)
})
test('Las etiquetas siguen al archivo al renombrar y separar temporadas sin pisar otra elección', () => {
  const season = identity(items[0])
  const first = identity({ title: 'Nueva', season: 1 })
  const second = identity({ title: 'Nueva', season: 2 })
  const labels = new Map([
    [season, { 1: 'main', 2: 'mixed', 3: 'filler' }],
    [second, { 1: 'recap' }],
  ])
  const before = items.slice(0, 3)
  const shifted = moveLabels(
    labels,
    before,
    before.map((m) => ({ ...m, episode: m.episode + 1 })),
  )
  assert.deepEqual(shifted.get(season), { 2: 'main', 3: 'mixed', 4: 'filler' })
  const after = before.map((m, i) => ({
    ...m,
    title: 'Nueva',
    season: i < 2 ? 1 : 2,
    episode: i < 2 ? i + 1 : 1,
  }))
  const moved = moveLabels(labels, before, after)
  assert.equal(moved.has(season), false)
  assert.deepEqual(moved.get(first), { 1: 'main', 2: 'mixed' })
  assert.deepEqual(moved.get(second), { 1: 'recap' })
  assert.equal(labels.get(season)[3], 'filler')
})
test('Tres progresos, una elección explícita, sin borrar la reproducción a medias', async () => {
  const { rows, skipped } = await compareLists(library, [mal], [ani], assert.fail)
  assert.equal(skipped.length, 0)
  assert.equal(rows.length, 1)
  const [r] = rows
  assert.equal(r.selected, true)
  assert.equal(r.source, 'mal')
  assert.deepEqual(
    changesFor(r).incoming.map((m) => m.episode),
    [5, 6, 7],
  )
  assert.deepEqual(
    changesFor(r).remote.map((m) => m.provider),
    ['anilist'],
  )
  assert.deepEqual(changesFor(r, ['mal', 'anilist']).remote, [])
  assert.deepEqual(changesFor(r, ['local']).incoming, [])
  r.source = 'local'
  assert.equal(changesFor(r).lower, true)
  assert.equal(advances(r), false)
  assert.equal(changesFor(r).remote.length, 2)
  r.source = 'anilist'
  assert.equal(changesFor(r).remote[0].after.progress, 5)
})
test('Solo se sugieren los cambios que suben el avance', async () => {
  const unseen = seasons(
    [{ title: 'Serie', items: items.map((m) => ({ ...m, watched: false })) }],
    () => ({
      selection: { source: 'anilist', id: 21 },
      linkedId: 21,
      malId: 20,
      episodes: 30,
    }),
  )
  const added = await compareLists(unseen, null, [], assert.fail)
  assert.equal(added.rows[0].selected, false)
  const status = await compareLists([], [{ ...ani, id: 20, status: 'paused' }], [ani], assert.fail)
  assert.equal(status.rows[0].selected, false)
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
  assert.equal(
    following({ items: [...items.slice(0, 3), { season: 1, episode: 9, position: 12 }] }, () => false),
    undefined,
  )
})
test('La campana solo anuncia el estreno más reciente a quien ya iba al día', () => {
  const premiere = { media: { id: 235 }, episode: 1225, airingAt: 1000000 }
  const rows = [premiere, { ...premiere, episode: 1224, airingAt: 999000 }]
  const now = premiere.airingAt * 1000
  const current = latestReleases(rows, now).get(235)
  assert.equal(episodeAlert(985, null, current, now - 1), undefined)
  assert.equal(episodeAlert(985, {}, current, now - 1), undefined)
  assert.equal(episodeAlert(1225, null, current, now - 1), 'aired')
  assert.equal(episodeAlert(1225, {}, current, now - 1), 'ready')
  assert.equal(episodeAlert(1225, null, current, now + 1), undefined)
  assert.equal(latestReleases([premiere], now - 1).size, 0)
  assert.equal(latestReleases(rows, now + 7 * 86400000).size, 0)
  assert.equal(episodeAlert(4, {}, undefined, now), undefined)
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
test('Los avisos cambian de temporada sin saltar huecos ni repetir un episodio empezado', () => {
  const last = { season: 1, episode: 12, watched: true }
  const next = { season: 2, episode: 1 }
  const find = (m, total = 12, unavailable = () => false) =>
    following({ items: [last, m] }, unavailable, () => total)
  assert.equal(find(next).local, next)
  assert.equal(find(next).season, 2)
  assert.equal(find(next).episode, 1)
  const extra = { season: 1, episode: 13 }
  assert.equal(
    following(
      { items: [last, extra, next] },
      () => false,
      () => 12,
    ).local,
    extra,
  )
  assert.equal(find(next, 13).season, 1)
  assert.equal(find(next, 13).episode, 13)
  assert.equal(find({ ...next, episode: 3 }).local, undefined)
  assert.equal(find({ ...next, episode: 3 }).episode, 1)
  assert.equal(find({ ...next, episode: 13 }).episode, 13)
  assert.equal(find({ ...next, position: 15 }), undefined)
  assert.equal(
    find(next, 12, () => true),
    undefined,
  )
  assert.equal(find({ ...next, season: 0 }).local, undefined)
  assert.equal(find({ ...next, season: 3 }).local, undefined)
})
test('Solo se anuncia una secuela inequívoca que aún no está en la biblioteca', () => {
  const entries = (...nodes) => ({
    ...chain[0],
    status: 'FINISHED',
    relations: { edges: nodes.map((node) => ({ node, relationType: 'SEQUEL' })) },
  })
  const last = { season: 1, episode: 11 }
  const found = (card, ids = []) => sequelOf(card, last, new Set(ids))
  assert.equal(found(entries(chain[1])), chain[1])
  assert.equal(found(entries(chain[1]), [2]), undefined)
  assert.equal(found(entries(chain[1], chain[2])), undefined)
  assert.equal(found(entries({ ...chain[1], format: 'MOVIE' })), undefined)
  assert.equal(found({ ...entries(chain[1]), episodes: 12 }), undefined)
})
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
