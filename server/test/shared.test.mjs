import assert from 'node:assert/strict'
import { test } from 'node:test'
import { LIMITS, MAX_PEOPLE, MAX_QUEUE, readRoom } from '../src/protocol.ts'
import { Room, TOGETHER } from '../src/room.ts'
import { Party, watching } from './party.mjs'

const breaks = { disconnect: true, close: true, resume: true, seconds: 30 }
const close = (party, id) => party.send(id, 'status', { hold: party.state.hold, player: 'away' })

test('consecutive changes to individual pause settings preserve the previous changes', () => {
  const p = new Party()
  for (const change of [{ disconnect: true }, { close: true }, { seconds: 30 }, { resume: false }]) {
    assert.ok(readRoom({ type: 'room', breaks: change }))
    p.send('host', 'room', { breaks: change })
  }
  assert.deepEqual(p.state.breaks, { ...breaks, resume: false })
  for (const invalid of [{}, [], { close: 1 }, { seconds: null }, { resume: 'false' }])
    assert.equal(readRoom({ type: 'room', breaks: invalid }), null)
})

test('the queue keeps the original author and unique ids across moves, departures and removals', () => {
  const p = new Party()
  const a = p.join('a', { card: 'Ana' })
  p.send(a, 'enqueue', { info: 'series1' })
  p.send('host', 'enqueue', { info: 'series2' })
  p.send(a, 'card', { body: 'newName' })
  p.send(a, 'leave')
  const [first, second] = p.state.queue
  assert.deepEqual(first, { id: 1, info: 'series1', by: a, card: 'Ana' })
  p.send('host', 'available', { revision: 2, body: 'both' })
  p.wait(TOGETHER)
  assert.deepEqual(p.last('host', 'state').state.availability, { host: 'both' })
  assert.ok(!p.stored.includes('both'))
  p.send('host', 'move', { revision: 2, id: first.id, index: 1 })
  assert.deepEqual(p.state.queue, [second, first])
  assert.deepEqual(p.state.availability, {})
  p.send('host', 'available', { revision: 2, body: 'old' })
  p.send('host', 'remove', { revision: 2, id: second.id })
  p.send('host', 'move', { revision: 3, id: first.id, index: 2 })
  assert.deepEqual(p.errors('host'), ['stale', 'stale', 'invalid'])
  assert.deepEqual(p.state.availability, {})
  assert.deepEqual(p.state.queue, [second, first])
  p.send('host', 'remove', { revision: 3, id: second.id })
  p.send('host', 'enqueue', { info: 'series3' })
  assert.equal(p.state.queue.length, 2)
  assert.ok(p.state.queue[1].id > second.id)
  assert.equal(p.state.revision, 5)
})

test('queue editors and playback controllers have independent permissions', () => {
  const p = new Party({ control: 'host' })
  const a = p.join()
  assert.equal(p.state.editors, 'host')
  p.send(a, 'room', { editors: 'everyone', breaks })
  p.send(a, 'enqueue', { info: 'first' })
  assert.deepEqual(p.state.queue, [])
  assert.equal(p.state.breaks.disconnect, false)
  p.send('host', 'room', { editors: 'everyone' })
  p.send(a, 'enqueue', { info: 'first' })
  p.send(a, 'enqueue', { info: 'second' })
  p.send(a, 'advance', { revision: 2, id: 2, after: 0 })
  assert.equal(p.state.media, null)
  p.send('host', 'room', { editors: 'host', control: 'everyone' })
  p.send(a, 'remove', { revision: 2, id: 2 })
  p.send(a, 'move', { revision: 2, id: 1, index: 1 })
  assert.deepEqual(p.errors(a), Array(5).fill('forbidden'))
  p.send(a, 'advance', { revision: 2, id: 2, after: 0 })
  assert.deepEqual(p.state.media, { n: 1, info: 'second' })
  assert.deepEqual(
    p.state.queue.map((q) => q.id),
    [1],
  )
  assert.equal(p.state.phase, 'waiting')
  assert.equal(p.state.revision, 3)
  assert.equal(p.state.position, 0)
  p.send('host', 'advance', { revision: 2, id: 2, after: 0 })
  p.send('host', 'advance', { revision: 3, id: 1, after: 0 })
  p.send('host', 'advance', { revision: 2, id: 1, after: 1 })
  assert.deepEqual(p.errors('host'), ['stale', 'stale', 'stale'])
  assert.equal(p.state.queue.length, 1)
  assert.equal(p.state.revision, 3)
})

test('full rooms fit in one client frame and store no unvalidated fields', () => {
  const card = 'A'.repeat(LIMITS.card)
  const info = 'B'.repeat(LIMITS.media)
  const body = 'C'.repeat(LIMITS.availability)
  const p = new Party({ card })
  for (let i = 1; i < MAX_PEOPLE; i++) p.join(String(i).padStart(12, '0'), { card })
  assert.equal(p.state.people.length, MAX_PEOPLE)
  p.send('host', 'room', { breaks: { ...breaks, secret: 'neverforward' } })
  for (let i = 0; i <= MAX_QUEUE; i++) p.send('host', 'enqueue', { info, secret: 'neverforward' })
  assert.equal(p.state.queue.length, 32)
  assert.deepEqual(p.errors('host'), ['queue-full'])
  p.send('host', 'media', { info, after: 0, play: true })
  for (const id of p.room.live.keys()) p.send(id, 'available', { revision: MAX_QUEUE, body })
  const frame = JSON.stringify({ type: 'state', state: p.state })
  assert.ok(frame.length > 100_000 && frame.length < 128 * 1024)
  assert.ok(!frame.includes('neverforward') && !p.stored.includes('neverforward'))
  assert.equal(readRoom({ type: 'enqueue', info: info + 'a' }), null)
  assert.equal(readRoom({ type: 'available', revision: 0, body: body + 'a' }), null)
  for (const seconds of [4, 300.5, 301, 30.1, '60', NaN])
    assert.equal(readRoom({ type: 'room', breaks: { ...breaks, seconds } }), null)
  assert.equal(readRoom({ type: 'room', breaks: { ...breaks, resume: 1 } }), null)
})

test('undo survives a speed change and pause, applies once and cannot rewind a newer seek', () => {
  const {
    party: p,
    ids: [a],
  } = watching(1)
  p.send(a, 'seek', { media: 1, position: 90_000, go: true })
  const first = p.state.undo
  assert.equal(first, p.state.last.n)
  p.send('host', 'seek', { media: 1, position: 240_000, go: true })
  const action = p.state.undo
  p.send('host', 'rate', { media: 1, rate: 1.25 })
  p.send('host', 'pause', { media: 1 })
  p.send('host', 'room', { control: 'host' })
  p.send('host', 'undo', { media: 1, action: first })
  p.send(a, 'undo', { media: 1, action })
  assert.deepEqual(p.errors(a), ['forbidden'])
  assert.equal(p.position, 240_000)
  assert.equal(p.state.undo, action)
  p.send('host', 'undo', { media: 1, action })
  assert.equal(p.position, 90_000)
  assert.equal(p.state.phase, 'paused')
  assert.equal(p.state.undo, undefined)
  p.send('host', 'undo', { media: 1, action })
  assert.deepEqual(p.errors('host'), ['stale', 'stale'])
  assert.equal(p.position, 90_000)
})

test('undo while playing stays in motion and a new episode cancels it', () => {
  const { party: p } = watching()
  p.send('host', 'seek', { media: 1, position: 20_000, go: true })
  p.wait(600)
  p.send('host', 'undo', { media: 1, action: p.state.undo })
  assert.equal(p.state.phase, 'playing')
  assert.equal(p.position, 10_000)
  p.wait(600)
  assert.equal(p.position, 10_600)
  p.send('host', 'seek', { media: 1, position: 20_000 })
  const action = p.state.undo
  p.send('host', 'media', { after: 1, info: 'ep2' })
  assert.equal(p.state.undo, undefined)
  p.send('host', 'undo', { media: 1, action })
  assert.deepEqual(p.errors('host'), ['stale'])
  assert.equal(p.position, 0)
})

test('a dropped viewer and a closed player stop the clock once until both load the paused frame', () => {
  const {
    party: p,
    ids: [a, b],
  } = watching()
  p.send('host', 'room', { breaks })
  const { token } = p.last(a, 'welcome')
  p.send(a, 'enqueue', { info: 'next' })
  p.send(a, 'available', { revision: 1, body: 'yes' })
  p.drop(a)
  assert.deepEqual(p.state.availability, {})
  assert.equal(p.state.phase, 'paused')
  assert.deepEqual(p.state.returning, [a])
  const hold = p.state.hold
  p.wait(1000)
  close(p, b)
  assert.deepEqual(p.state.returning, [a, b])
  assert.equal(p.state.hold, hold)
  p.ready('host')
  p.wait(2000)
  assert.equal(p.position, 10_000)
  assert.ok(p.back(a, token))
  assert.deepEqual(p.state.returning, [a, b])
  p.ready(a)
  assert.deepEqual(p.state.returning, [b])
  p.send(b, 'status', { player: 'ready', hold: hold - 1 })
  assert.equal(p.state.phase, 'paused')
  p.ready(b)
  assert.equal(p.state.phase, 'playing')
  assert.equal(p.state.returning, undefined)
  assert.equal(p.state.position, 10_000)
})

test('break timeout applies once from the first loss, and never starts an empty room', () => {
  const {
    party: p,
    ids: [a, b],
  } = watching()
  p.send('host', 'room', { breaks })
  p.drop(a)
  p.ready('host')
  p.wait(20_000)
  close(p, b)
  p.wait(9999)
  assert.equal(p.state.phase, 'paused')
  p.wait(1)
  assert.equal(p.state.phase, 'playing')
  assert.equal(p.position, 10_000)
  p.drop('host')
  p.wait(30_000)
  assert.equal(p.state.phase, 'paused')
  assert.equal(p.state.returning, undefined)
})

test('a network switch can replace the old socket before its close, even during a break', () => {
  const {
    party: p,
    ids: [a, b],
  } = watching()
  p.send('host', 'room', { breaks })
  const { token } = p.last(a, 'welcome')
  const old = p.state.hold
  assert.ok(p.back(a, token))
  assert.deepEqual(p.last(a, 'welcome').state.returning, [a])
  assert.equal(p.state.phase, 'paused')
  p.ready('host')
  close(p, b)
  p.ready(a)
  assert.deepEqual(p.state.returning, [b])
  assert.ok(p.back(a, token))
  p.ready(b)
  assert.deepEqual(p.state.returning, [a])
  p.send(a, 'status', { player: 'ready', hold: old })
  assert.equal(p.state.phase, 'paused')
  p.ready(a)
  assert.equal(p.state.phase, 'playing')
  p.send(a, 'status', { player: 'away', hold: old })
  assert.equal(p.state.phase, 'playing')
  p.send(a, 'leave')
  assert.equal(p.state.phase, 'playing')
  assert.equal(p.state.returning, undefined)
})

test('the host can cancel automatic resume and the room never resumes a manual pause', () => {
  const {
    party: p,
    ids: [a],
  } = watching(1)
  p.send('host', 'room', { breaks })
  close(p, a)
  p.send('host', 'room', { breaks: { ...breaks, resume: false } })
  p.ready()
  p.wait(35_000)
  assert.equal(p.state.phase, 'paused')
  p.send('host', 'room', { breaks })
  p.send('host', 'play', { media: 1 })
  p.send('host', 'pause', { media: 1 })
  p.ready()
  close(p, a)
  p.ready(a)
  p.wait(35_000)
  assert.equal(p.state.phase, 'paused')
})

test('interruptions respect the selected triggers, manual controls and a new episode', () => {
  const {
    party: p,
    ids: [a, b],
  } = watching()
  p.send('host', 'room', { breaks: { ...breaks, disconnect: false, resume: false } })
  p.drop(a)
  assert.equal(p.state.phase, 'playing')
  close(p, b)
  p.ready()
  p.wait(45_000)
  assert.equal(p.state.phase, 'paused')
  assert.equal(p.state.returning, undefined)
  p.send('host', 'room', { breaks })
  p.send('host', 'play', { media: 1 })
  close(p, b)
  p.ready('host')
  p.send('host', 'play', { media: 1 })
  assert.equal(p.state.phase, 'playing')
  assert.equal(p.state.returning, undefined)
  p.ready(b)
  close(p, b)
  p.send('host', 'pause', { media: 1 })
  p.ready()
  p.wait(45_000)
  assert.equal(p.state.phase, 'paused')
  p.send('host', 'play', { media: 1 })
  close(p, b)
  p.send('host', 'media', { after: 1, info: 'new', play: true })
  p.ready('host')
  close(p, b)
  assert.equal(p.state.phase, 'playing')
  assert.equal(p.state.returning, undefined)
  const late = p.join()
  p.drop(late)
  assert.equal(p.state.phase, 'playing')
})

test('old rooms gain defaults, current rooms keep their queue, undo and break on recovery', () => {
  const {
    party: p,
    ids: [a],
  } = watching(1, { control: 'host' })
  const old = JSON.parse(p.stored)
  for (const key of ['revision', 'queue', 'editors', 'breaks']) delete old[key]
  const live = structuredClone([...p.room.live])
  for (const [, state] of live) delete state.watching
  p.room = Room.load(old, live, [], p.out, p.now)
  assert.equal(p.state.editors, 'host')
  assert.deepEqual(p.state.queue, [])
  assert.equal(p.state.revision, 0)
  assert.equal(p.state.breaks.close, false)
  p.send('host', 'room', { breaks })
  p.send('host', 'enqueue', { info: 'next' })
  p.send('host', 'seek', { media: 1, position: 250_000, go: true })
  p.drop(a)
  const before = p.state
  p.room = Room.load(JSON.parse(p.stored), p.room.live, [], p.out, p.now)
  assert.deepEqual(p.state, before)
  p.ready('host')
  p.wait(30_000)
  assert.equal(p.state.phase, 'playing')
})
