import { test } from 'node:test'
import assert from 'node:assert/strict'
import { REACH, listed, scan } from '../src/discovery/listing.ts'

const anilist = (...entries) => ({
  provider: 'anilist',
  entries: entries.map(([id, malId]) => ({ id, malId })),
})
const mal = (...ids) => ({ provider: 'mal', entries: ids.map((id) => ({ id, malId: id })) })

test('Los identificadores de AniList bastan si incluyen toda la lista de MyAnimeList', () => {
  assert.deepEqual(listed([anilist([1, 10], [2, null])]), { ids: [1, 2] })
  assert.deepEqual(listed([mal(10), anilist([1, 10], [2, null])]), { ids: [1, 2] })
})

test('Con series solo en MyAnimeList no se pierden las que solo están en AniList', () => {
  assert.deepEqual(listed([mal(10, 30), anilist([1, 10], [2, null], [4, 40])]), {
    malIds: [10, 30, 40],
    rest: [2],
  })
  assert.deepEqual(listed([mal(10)]), { malIds: [10], rest: [] })
  assert.deepEqual(listed([]), { ids: [] })
})

test('La búsqueda salta páginas vacías, se detiene al encontrar y tiene un límite', async () => {
  const pages = (count, match) => {
    const read = []
    return [
      read,
      async (page) => {
        read.push(page)
        return { media: [{ id: page }], pageInfo: { hasNextPage: page < count } }
      },
      (a) => a.id === match,
    ]
  }
  let [read, load, keep] = pages(50, 4)
  assert.equal((await scan(load, 2, keep)).page, 4)
  assert.deepEqual(read, [2, 3, 4])
  ;[read, load, keep] = pages(50, 99)
  const last = await scan(load, 1, keep)
  assert.deepEqual([last.page, read.length, last.pageInfo.hasNextPage], [REACH, REACH, true])
  ;[read, load, keep] = pages(2, 99)
  assert.equal((await scan(load, 1, keep)).pageInfo.hasNextPage, false)
  assert.equal(read.length, 2)
})
