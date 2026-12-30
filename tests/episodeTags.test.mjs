import assert from 'node:assert/strict'
import { test } from 'node:test'
import { afterExtras, EpisodeGuide, pagesFor } from '../src/lib/episodeTags.ts'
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
    return offset ? {} : { 26: 'recap', 97: 'filler' }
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
})

test('Cambiar de temporada interrumpe la paginación y descarta etiquetas tardías', async () => {
  const calls = []
  const guide = new EpisodeGuide(
    async (id, offset) => {
      calls.push([id, offset])
      return id === 20 ? { 97: 'filler' } : { 5: 'recap' }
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
