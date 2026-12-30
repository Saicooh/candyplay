import { test } from 'node:test'
import assert from 'node:assert/strict'
import './texts.mjs'
import { mergeCatalog } from '../src/lib/catalog.ts'
import { playbackPlan } from '../src/lib/playbackPlan.ts'
import { group, sameEpisode } from '../src/lib/series.ts'
import { episodeName } from '../src/lib/format.ts'

const file = (id, extra = {}) => ({
  id,
  seriesId: 1,
  episodeId: id,
  title: 'Serie',
  path: 'D:/A/' + id + '.mkv',
  season: 1,
  episode: id,
  played: 0,
  position: 0,
  watched: false,
  ...extra,
})
const usable = (m) => !m.missing

test('Los cambios parciales conservan archivos, borrados y preferencias al llegar fuera de orden', () => {
  const initial = {
    revision: 4,
    items: [file(1), file(3), file(4)],
    folders: [],
    series: [],
    choices: {},
    seasons: [],
  }
  const updated = mergeCatalog(initial, {
    base: 4,
    revision: 6,
    items: [file(2), file(3, { watched: true })],
    removed: [4],
  })
  assert.deepEqual(
    updated.items.map((m) => m.id),
    [1, 2, 3],
  )
  assert.equal(updated.items[0], initial.items[0])
  assert.equal(updated.items[2].watched, true)
  assert.equal(updated.choices, initial.choices)
  assert.equal(mergeCatalog(updated, { base: 4, revision: 5, items: [] }), updated)
  assert.equal(mergeCatalog(updated, { base: 7, revision: 8, items: [] }), undefined)
  const latest = mergeCatalog(updated, {
    ...initial,
    base: 4,
    revision: 8,
    metadata: true,
    items: [file(2), file(3, { watched: true })],
    removed: [4],
    series: [{ title: 'Serie', paused: true }],
  })
  assert.equal(latest.series[0].paused, true)
  assert.deepEqual(
    latest.items.map((m) => m.id),
    [1, 2, 3],
  )
  assert.equal(
    mergeCatalog(updated, { ...initial, base: 6, revision: 6, items: [] }).items,
    updated.items,
  )
})

test('Los especiales numerados se reproducen por identidad y conservan sus versiones', () => {
  const extra = (id, kind, episodeId = id) => file(id, { season: 0, episode: 1, kind, episodeId })
  const [s, other] = group([
    extra(1, 'NCOP'),
    extra(2, 'NCED'),
    extra(3, 'OVA'),
    extra(4, 'NCOP', 1),
    file(5, { seriesId: 2 }),
  ])
  assert.equal(other.items.length, 1)
  assert.equal(s.items.length, 3)
  const current = s.items[1]
  assert.equal(episodeName(current), 'NCOP 1')
  assert.equal(sameEpisode(current, current.variants[1]), true)
  const { options } = playbackPlan({ current, series: s.items, queue: [], usable, autoNext: true })
  assert.equal(options.episodes.filter((e) => e.now).length, 1)
  assert.equal(options.previous, s.items[0].id)
  assert.equal(options.next.id, s.items[2].id)
})

test('El plan separa cola, navegación manual, edición y avance con guía tardía', () => {
  const current = file(2, { path: 'D:/B/2.mkv' })
  const series = [
    file(1),
    current,
    file(3, { variants: [file(3), file(33, { path: 'D:/B/3.mkv', episodeId: 3, episode: 3 })] }),
    file(4),
  ]
  const tags = { 3: 'filler' }
  const inputs = {
    current,
    series,
    queue: [current, file(7)],
    usable,
    autoNext: true,
    skipExtras: true,
    tag: (n) => tags[n],
  }
  const { options, guide } = playbackPlan(inputs)
  assert.equal(options.previous, 1)
  assert.equal(options.next.id, 33)
  assert.equal(options.autoTarget.id, 4)
  assert.deepEqual(
    options.queue.map((m) => m.id),
    [7],
  )
  tags[3] = 'main'
  assert.equal(guide.resolve().id, 33)
  tags[3] = 'filler'
  assert.equal(playbackPlan({ ...inputs, series: series.slice(0, 3) }).options.autoNext, false)
  const gap = playbackPlan({ ...inputs, series: [current, file(4)] })
  assert.ok(gap.options.next.gap)
  assert.equal(gap.guide, undefined)
  assert.equal(playbackPlan({ ...inputs, autoNext: false }).guide, undefined)
})
