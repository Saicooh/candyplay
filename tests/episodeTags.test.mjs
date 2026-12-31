import assert from 'node:assert/strict'
import { test } from 'node:test'
import { afterExtras, EpisodeGuide, isExtra, pagesFor, pick } from '../src/lib/episodeTags.ts'
import { readSettings } from '../src/lib/settings.ts'
import { run, skip } from './lua.mjs'

const episode = (episode) => ({ episode, season: 1 })

test('Solo consulta páginas de la biblioteca, empezando por el episodio actual', () => {
  const local = [99, 100, 101, 401, 450].map(episode)
  assert.deepEqual(pagesFor(local, 401), [400, 0, 100])
})

test('La caché distingue fichas y páginas, comparte peticiones y conserva resultados sin conexión', async () => {
  const storage = {
    getItem() {
      return this.data
    },
    setItem(_, data) {
      this.data = data
    },
  }
  let requests = 0
  const load = async (_, offset) => {
    requests++
    return { tags: offset ? {} : { 7: 'mixed', 26: 'recap', 97: 'filler' } }
  }
  const guide = new EpisodeGuide(load, storage)
  await Promise.all([guide.load(20, 0), guide.load(20, 0), guide.load(20, 100)])
  const fresh = new EpisodeGuide(load, storage)
  assert.deepEqual(await fresh.load(20, 100), {})
  assert.equal(fresh.cached(21, 0), undefined)
  assert.equal(requests, 2)
  storage.data = JSON.stringify([['20/0', { at: 0, tags: guide.cached(20, 0) }]])
  const offline = new EpisodeGuide(async () => {
    throw Error('offline')
  }, storage)
  await assert.rejects(offline.load(20, 0))
  assert.equal(offline.cached(20, 0)[97], 'filler')
  assert.equal(offline.cached(20, 0)[26], 'recap')
  assert.equal(offline.cached(20, 0)[7], 'mixed')
})

test('La guía anterior sigue disponible hasta actualizar el canon y el relleno', async () => {
  const storage = {
    data: JSON.stringify([['235/900', { at: Date.now(), tags: { 996: 'filler' } }]]),
    getItem() {
      return this.data
    },
    setItem(_, data) {
      this.data = data
    },
  }
  const tags = { 993: 'main', 996: 'filler' }
  const guide = new EpisodeGuide(async () => ({ tags }), storage)
  assert.deepEqual(guide.cached(235, 900), { 996: 'filler' })
  assert.deepEqual(await guide.load(235, 900), tags)
  const offline = new EpisodeGuide(() => assert.fail('No debe consultar la red'), storage)
  assert.deepEqual(await offline.load(235, 900), tags)
})

test('Sin AnimeFillerList se conservan sus etiquetas y se reintenta en una hora', async (t) => {
  t.mock.timers.enable({ apis: ['Date'], now: 1e12 })
  const answers = [
    { tags: { 7: 'mixed' } },
    { tags: { 7: 'filler' }, partial: true },
    { tags: { 8: 'filler' } },
  ]
  const guide = new EpisodeGuide(async () => answers.shift(), { getItem: () => null, setItem() {} })
  await guide.load(20, 0)
  t.mock.timers.tick(8 * 86400000)
  assert.deepEqual(await guide.load(20, 0), { 7: 'mixed' })
  t.mock.timers.tick(1800000)
  await guide.load(20, 0)
  assert.equal(answers.length, 1)
  t.mock.timers.tick(1800000)
  assert.deepEqual(await guide.load(20, 0), { 8: 'filler' })
})

test('Cambiar de temporada interrumpe la paginación y descarta etiquetas tardías', async () => {
  const calls = []
  const guide = new EpisodeGuide(
    async (id, offset) => {
      calls.push([id, offset])
      return { tags: id === 20 ? { 97: 'filler' } : { 5: 'recap' } }
    },
    { getItem: () => null, setItem() {} },
  )
  let visible
  const update = (tags) => {
    visible = tags
  }
  const cancel = guide.watch(20, [0, 100], update)
  cancel()
  guide.watch(21, [0], update)
  await new Promise((resolve) => setImmediate(resolve))
  assert.deepEqual(calls, [
    [20, 0],
    [21, 0],
  ])
  assert.deepEqual(visible, { 5: 'recap' })
})

test('Desactivar las notificaciones de Windows conserva la campana de Inicio', () => {
  assert.equal(readSettings('{}').windowsAlerts, true)
  const saved = readSettings('{"windowsAlerts":false}')
  assert.equal(saved.windowsAlerts, false)
  assert.equal(saved.episodeAlerts, true)
  assert.equal(readSettings('{"episodeAlerts":false}').episodeAlerts, false)
})

test('El filtro separa el relleno y deja los mixtos con los principales', () => {
  const all = [1, 2, 3, 4].map(episode)
  const tags = { 2: 'filler', 3: 'mixed', 4: 'recap' }
  const numbers = (shown) => pick(all, tags, shown).map((m) => m.episode)
  assert.deepEqual(numbers('all'), [1, 2, 3, 4])
  assert.deepEqual(numbers('main'), [1, 3])
  assert.deepEqual(numbers('extras'), [2, 4])
  assert.equal(readSettings('{}').episodeTags, true)
  assert.equal(readSettings('{"episodeTags":false}').episodeTags, false)
})

test('Solo se omiten episodios seguidos, accesibles y sin una reproducción a medias', () => {
  assert.equal(readSettings(null).skipExtras, false)
  assert.equal(readSettings('{"skipExtras":true}').skipExtras, true)
  const [a, b, c, d] = [99, 100, 101, 102].map(episode)
  const next = (...items) =>
    afterExtras(
      [a, ...items],
      a,
      (n) => ({ 100: 'filler', 101: 'recap' })[n],
      (m) => !m.missing,
    )
  assert.equal(next(b, c, d), d)
  assert.equal(next(b, d), undefined)
  assert.equal(next(b, { ...c, missing: true }, d), undefined)
  assert.equal(next(b, { ...c, position: 10 }, d).episode, 101)
  assert.equal(next(b, c, { ...d, season: 2 }), undefined)
  assert.equal(next(b, c), undefined)
  // Mixed episodes also tell the original story.
  assert.equal(isExtra('mixed'), false)
  assert.equal(
    afterExtras(
      [a, b, c],
      a,
      (n) => ({ 100: 'filler', 101: 'mixed' })[n],
      () => true,
    ),
    c,
  )
})

test(
  'mpv aplica las etiquetas que llegan durante el vídeo y mantiene la cola y Siguiente',
  { skip },
  () => {
    run(
      `
    local episode = require 'episode'
    messages['candy-autoplay']('{"id":10}')
    assert(episode.upcoming().target.id == 8)
    S.ready, S.duration, S.position = true, 1200, 1200
    observed['eof-reached'](nil, true)
    assert(S.card.till and episode.upcoming().target.id == 10)
    S.queue = {{id=9, label='9'}}
    assert(episode.upcoming().target.id == 9)
  `,
      {
        opts: {
          guideToken: 'first',
          autoNext: true,
          next: { id: 8, label: '8' },
          episodes: [{ id: 7, now: true }, { id: 8 }, { id: 9 }, { id: 10, label: '10' }],
        },
      },
    )
  },
)

test('mpv recupera el episodio mixto que la guía anterior iba a saltar', { skip }, () => {
  run(
    `
    local episode = require 'episode'
    messages['candy-autoplay']('{"id":8}')
    S.ready, S.duration, S.position = true, 1200, 1200
    observed['eof-reached'](nil, true)
    assert(S.card.till and episode.upcoming().target.id == 8)
  `,
    {
      opts: {
        guideToken: 'refreshed',
        autoNext: true,
        next: { id: 8, label: '8' },
        autoTarget: { id: 10, label: '10' },
        episodes: [{ id: 7, now: true }, { id: 8, label: '8' }, { id: 9 }, { id: 10, label: '10' }],
      },
    },
  )
})

test('mpv detiene el avance si solo quedan extras y la guía llega durante el vídeo', { skip }, () => {
  run(
    `
    local episode = require 'episode'
    messages['candy-autoplay']('{"id":null}')
    S.ready, S.duration, S.position = true, 1200, 1200
    observed['eof-reached'](nil, true)
    assert(not S.card.till and episode.upcoming().target.id == 8)
  `,
    { opts: { guideToken: 'second', autoNext: true, next: { id: 8, label: '8' } } },
  )
})

test('mpv conserva Siguiente y la cola manual al omitir relleno al final del vídeo', { skip }, () => {
  run(
    `
    local episode = require 'episode'
    assert(episode.upcoming().target.id == 8)
    S.ready, S.duration, S.position = true, 1200, 1200
    observed['eof-reached'](nil, true)
    assert(S.card.till and episode.upcoming().target.id == 10)
    S.queue = {{id=9, label='9'}}
    assert(episode.upcoming().target.id == 9)
  `,
    { opts: { autoNext: true, next: { id: 8, label: '8' }, autoTarget: { id: 10, label: '10' } } },
  )
})
