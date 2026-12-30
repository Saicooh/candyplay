import assert from 'node:assert/strict'
import { test } from 'node:test'
import { planMerge } from '../src/lib/merge.ts'

const entry = (id, malId, progress, status = 'watching') => ({
  id,
  malId,
  title: 'Serie ' + id,
  total: 12,
  status,
  progress,
  score: 9,
})
const page = (media, hasNextPage = false) => ({ media, pageInfo: { hasNextPage } })

test('Se conserva el mayor avance en ambas direcciones y cada cuenta mantiene su nota', async () => {
  const mal = [entry(1, 1, 8, 'paused'), entry(2, 2, 1), entry(3, 3, 4)]
  const anilist = [entry(2, 1, 5), entry(1, 2, 12, 'finished'), entry(9, 3, 4, 'dropped')]
  const plan = await planMerge(mal, anilist, assert.fail)
  assert.deepEqual(plan.skipped, [])
  assert.deepEqual(plan.changes, [
    {
      title: 'Serie 1',
      provider: 'anilist',
      mediaId: 2,
      before: { status: 'watching', progress: 5 },
      after: { status: 'paused', progress: 8 },
    },
    {
      title: 'Serie 1',
      provider: 'mal',
      mediaId: 2,
      before: { status: 'watching', progress: 1 },
      after: { status: 'finished', progress: 12 },
    },
  ])
  assert.deepEqual(await planMerge([], [], assert.fail), { changes: [], skipped: [] })
})

test('Una serie que se vuelve a ver no se compara con la primera vez', async () => {
  const again = (id, progress) => entry(id, id, progress, 'rewatching')
  const mal = [again(1, 9), entry(2, 2, 12, 'finished'), again(3, 9), again(4, 2), again(5, 12)]
  const anilist = [
    entry(1, 1, 12, 'finished'),
    again(2, 9),
    entry(3, 3, 11),
    again(4, 6),
    entry(5, 5, 12, 'finished'),
  ]
  const plan = await planMerge(mal, anilist, assert.fail)
  assert.deepEqual(plan.skipped, ['Serie 1', 'Serie 2', 'Serie 3', 'Serie 5'])
  assert.deepEqual(plan.changes, [
    {
      title: 'Serie 4',
      provider: 'mal',
      mediaId: 4,
      before: { status: 'rewatching', progress: 2 },
      after: { status: 'rewatching', progress: 6 },
    },
  ])
})

test('Se completan las dos listas incluso con pendientes de cero episodios', async () => {
  const mal = [entry(5, 5, 0, 'pending')]
  const anilist = [entry(5, 18, 2)]
  const plan = await planMerge(mal, anilist, async (ids, n) => {
    assert.deepEqual(ids, [5])
    assert.equal(n, 1)
    return page([{ id: 33, idMal: 5, episodes: 12 }])
  })
  assert.deepEqual(plan.changes, [
    {
      title: 'Serie 5',
      provider: 'mal',
      mediaId: 18,
      before: null,
      after: { status: 'watching', progress: 2 },
    },
    {
      title: 'Serie 5',
      provider: 'anilist',
      mediaId: 33,
      before: null,
      after: { status: 'pending', progress: 0 },
    },
  ])
  const next = await planMerge(
    [...mal, entry(18, 18, 2)],
    [...anilist, entry(33, 5, 0, 'pending')],
    assert.fail,
  )
  assert.deepEqual(next, { changes: [], skipped: [] })
})

test('No se adivinan equivalencias por nombre, ID numérico o vínculos ambiguos', async () => {
  const mal = [1, 2, 3, 4, 5].map((id) => entry(id, id, 6))
  const anilist = [entry(1, null, 2), entry(7, 2, 5), entry(8, 2, 3)]
  const plan = await planMerge(mal, anilist, async (ids, n) => {
    assert.deepEqual(ids, [1, 3, 4, 5])
    if (n === 1)
      return page(
        [
          { id: 33, idMal: 3 },
          { id: 1, idMal: 4 },
        ],
        true,
      )
    assert.equal(n, 2)
    return page([
      { id: 34, idMal: 3 },
      { id: 55, idMal: 5, episodes: 4 },
    ])
  })
  assert.equal(plan.changes.length, 0)
  assert.equal(plan.skipped.length, 6)
})

test('Se consultan por lotes las fichas que faltan y se descarta una comparación incompleta', async () => {
  const mal = Array.from({ length: 65 }, (_, i) => entry(i + 1, i + 1, 5))
  const sizes = []
  const { changes } = await planMerge(mal, [], async (ids) => {
    sizes.push(ids.length)
    return page(ids.map((id) => ({ idMal: id, id: id + 1000 })))
  })
  assert.deepEqual(sizes, [30, 30, 5])
  assert.equal(changes.length, 65)
  await assert.rejects(
    planMerge(mal, [], async () => {
      throw new Error('sin conexión')
    }),
    /sin conexión/,
  )
})
