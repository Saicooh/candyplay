import { test } from 'node:test'
import assert from 'node:assert/strict'
import './texts.mjs'
import { localIndex, savedKey, scoreOf } from '../src/discovery/anime.ts'
import { malCatalog } from '../src/discovery/mal.ts'
import { formatLabel } from '../src/lib/artwork.ts'

function entry(id, rank, fields = {}) {
  return {
    ranking: { rank },
    node: { id, title: 'Una serie', nsfw: 'white', ...fields },
  }
}

test('MyAnimeList conserva el puesto, los dos decimales y los datos de la ficha', () => {
  const item = entry(42, 31, {
    mean: 9.24,
    media_type: 'tv',
    status: 'finished_airing',
    start_date: '2023-09-29',
    num_episodes: 28,
    synopsis: 'Una historia.',
    genres: [{ name: 'Adventure' }],
    alternative_titles: { en: 'A series' },
    main_picture: { large: 'https://cdn.myanimelist.net/images/anime/1/2.webp' },
  })
  const { Page } = malCatalog({ data: [item], paging: { next: 'page-3' } })
  const [card] = Page.media
  assert.equal(Page.pageInfo.hasNextPage, true)
  assert.equal(card.id, 'mal:42')
  assert.equal(card.idMal, 42)
  assert.equal(scoreOf(card), '9,24')
  assert.equal(scoreOf({ averageScore: 92 }), '9,2')
  assert.deepEqual(card.mal, { rank: 31, genres: ['Adventure'], description: 'Una historia.' })
  assert.equal(card.title.english, 'A series')
  assert.equal(card.coverImage.extraLarge, item.node.main_picture.large)
  assert.equal(card.status, 'FINISHED')
  assert.equal(card.format, 'TV')
  assert.equal(formatLabel('TV_SPECIAL'), 'Especial de TV')
  assert.equal(formatLabel('SPECIAL'), 'Especial')
  assert.equal(card.episodes, 28)
  assert.deepEqual(card.startDate, { year: 2023, month: 9, day: 29 })
})

test('El filtrado de MyAnimeList descarta duplicados y contenido adulto sin renumerar', () => {
  const { Page } = malCatalog({
    data: [
      entry(51, 1, { nsfw: 'black' }),
      entry(52, 2, { rating: 'rx' }),
      entry(53, 3, { nsfw: undefined }),
      entry(54, 4, {
        start_date: '2026',
        main_picture: { large: 'https://example.com/poster.jpg' },
      }),
      entry(54, 5),
    ],
  })
  assert.equal(Page.media.length, 1)
  const [card] = Page.media
  assert.equal(card.mal.rank, 4)
  assert.equal(card.coverImage.extraLarge, null)
  assert.equal(scoreOf(card), '')
  assert.deepEqual(card.startDate, { year: 2026, month: null, day: null })
  assert.equal(Page.pageInfo.hasNextPage, false)
  assert.throws(() => malCatalog({ error: 'bad response' }))
  assert.throws(() => malCatalog({ data: [entry(0, 1)] }))
  assert.throws(() => malCatalog({ data: [entry(2, -1)] }))
})

test('Pendientes y la biblioteca cruzan ambos catálogos sin confundir números de ID iguales', () => {
  const [mal] = malCatalog({ data: [entry(23, 1)] }).Page.media
  const anilist = { id: 567, idMal: 23 }
  const other = { id: 23, idMal: null }
  assert.equal(savedKey(mal), savedKey(anilist))
  assert.notEqual(savedKey(mal), savedKey(other))
  const current = { season: 1, watched: false }
  const series = { current, items: [current] }
  const local = localIndex(
    [series],
    () => anilist.id,
    () => anilist.idMal,
  )
  assert.equal(local.get(mal.id).episode, current)
  assert.equal(local.get(mal.id), local.get(anilist.id))
  assert.equal(local.has(other.id), false)
  assert.equal(
    localIndex(
      [series],
      () => null,
      () => anilist.idMal,
    ).size,
    0,
  )
})
