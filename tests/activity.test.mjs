import assert from 'node:assert/strict'
import { test } from 'node:test'
import { cardIds, seasonIds, states } from '../src/lib/activity.ts'
import { locales } from './texts.mjs'

test('Una ficha de MyAnimeList solo permite editar AniList tras verificar la coincidencia', () => {
  const mal = { id: 'mal:320', idMal: 320 }
  const unresolved = { mal: 320, anilist: null }
  assert.deepEqual(cardIds(mal), unresolved)
  assert.deepEqual(cardIds(mal, { id: 320, idMal: 17 }), unresolved)
  assert.deepEqual(cardIds(mal, mal), unresolved)
  assert.deepEqual(cardIds(mal, { id: 17, idMal: 320 }), { mal: 320, anilist: 17 })
})

test('La ficha de AniList mantiene los identificadores de cada servicio separados', () => {
  const card = { id: 55, idMal: null }
  assert.deepEqual(cardIds(card), { anilist: 55, mal: null })
  assert.deepEqual(cardIds(card, { id: 56, idMal: 55 }), { anilist: 55, mal: null })
  assert.deepEqual(cardIds(card, { id: 55, idMal: 80 }), { anilist: 55, mal: 80 })
})

test('Una portada sin vínculo de temporada, local o de TMDB no autoriza cambios en la lista', () => {
  const info = { selection: { source: 'anilist', id: 25 }, linkedId: 25, malId: 41 }
  assert.deepEqual(seasonIds(info), { mal: 41, anilist: 25 })
  assert.deepEqual(seasonIds({ ...info, malId: null }), { mal: null, anilist: 25 })
  assert.deepEqual(seasonIds(), {})
  assert.deepEqual(seasonIds({ ...info, linkedId: null }), {})
  assert.deepEqual(seasonIds({ ...info, linkedId: 26 }), {})
  for (const source of ['local', 'movie', 'tv']) {
    assert.deepEqual(seasonIds({ ...info, selection: { source, id: 25 } }), {})
  }
})

test('Todos los estados de actividad tienen un nombre en cada idioma', () => {
  assert.equal(states.length, 6)
  for (const locale of Object.values(locales)) {
    assert.deepEqual(Object.keys(locale.dialogs.activity.states).sort(), [...states].sort())
  }
})
