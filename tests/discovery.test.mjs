import { test } from 'node:test'
import assert from 'node:assert/strict'
import './texts.mjs'
import {
  countdown,
  dateKey,
  dayAt,
  homeRows,
  localIndex,
  premiere,
  seasonAt,
  suggestion,
  windowFor,
} from '../src/discovery/anime.ts'

test('Las emisiones usan días locales contiguos, incluso al cambiar la hora y el año', () => {
  for (const date of [new Date(2026, 8, 6, 17), new Date(2026, 3, 4, 12), new Date(2026, 11, 31, 22)]) {
    const time = date.getTime()
    const range = windowFor(time)
    assert.equal(range.from + 1, new Date(2026, date.getMonth(), date.getDate()).getTime() / 1000)
    assert.equal(range.to, windowFor(dayAt(time, 1)).from + 1)
    assert.equal(range.to, new Date(2026, date.getMonth(), date.getDate() + 1).getTime() / 1000)
  }
  const next = dayAt(new Date(2026, 11, 31, 22).getTime(), 1)
  assert.equal(dateKey(next), 20270101)
  assert.deepEqual(seasonAt(next), { season: 'WINTER', year: 2027 })
})

test('Las cuentas regresivas cambian al emitirse y los estrenos sin día no inventan una fecha', () => {
  assert.equal(countdown(3601, 0), 'En 1 h 1 min')
  assert.equal(countdown(3601, 3600001), 'En 1 min')
  assert.equal(countdown(3601, 3601000), 'Emitido')
  assert.equal(countdown(172800, 0), 'En 2 días')
  const now = new Date(2026, 11, 31, 23).getTime()
  assert.equal(premiere({ startDate: { year: 2027 } }, now), '2027')
  assert.match(premiere({ startDate: { year: 2027, month: 1, day: 1 } }, now), /En un día/)
})

test('Inicio excluye portadas repetidas, ocultas y del banner y prioriza la próxima emisión', () => {
  const media = (id) => ({ id })
  const entry = (id, airingAt) => ({ media: media(id), airingAt })
  const data = {
    today: { airingSchedules: [entry(1, 1), entry(2, 2), entry(2, 6), entry(3, 8), entry(4, 9)] },
    current: { media: [media(4), media(5)] },
    trending: { media: [media(5), media(6), { id: 7, status: 'NOT_YET_RELEASED' }] },
    upcoming: { media: [media(6), media(7)] },
  }
  const rows = homeRows(data, new Set([3]), 5000, (a) => a.id !== 4)
  assert.deepEqual(
    rows.today.map((s) => s.airingAt),
    [6, 1],
  )
  assert.deepEqual(rows.current, [media(5)])
  assert.deepEqual(rows.trending, [media(6)])
  assert.deepEqual(rows.upcoming, [media(7)])
})

test('La ficha apunta al episodio de la temporada identificada y respeta el progreso', () => {
  const first = { season: 1, episode: 1, watched: true }
  const current = { season: 2, episode: 2, position: 45 }
  const series = {
    current,
    items: [first, { season: 2, episode: 1 }, current, { season: 3, episode: 1 }],
  }
  const links = localIndex([series], (e) => [null, 123, 456, null][e.season])
  assert.equal(links.size, 2)
  assert.equal(links.get(123).episode, first)
  assert.equal(links.get(123).finished, true)
  assert.equal(links.get(456).episode, current)
  assert.equal(links.get(456).finished, false)
})

test('El salto del banner se ofrece al final y no salta episodios ausentes', () => {
  const current = { season: 1, episode: 1, duration: 1200, position: 1170 }
  const next = { season: 1, episode: 2 }
  const s = { current, items: [current, next, { season: 1, episode: 3 }] }
  assert.equal(
    suggestion(s, () => false),
    next,
  )
  assert.equal(
    suggestion(s, (e) => e === next),
    undefined,
  )
  assert.equal(
    suggestion(s, () => true),
    undefined,
  )
  current.position--
  assert.equal(
    suggestion(s, () => false),
    undefined,
  )
})
