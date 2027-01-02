// The real worker in Cloudflare's own engine, on this computer.
import assert from 'node:assert/strict'
import { after, before, test } from 'node:test'
import { createTestHarness } from 'wrangler'
import { LIMITS, MAX_QUEUE } from '../src/protocol.ts'
import { at, closeAll, create, enter, suite } from './suite.mjs'

const server = createTestHarness({
  workers: [{ configPath: new URL('../wrangler.jsonc', import.meta.url) }],
})
before(async () => {
  at.url = (await server.listen()).url
})
after(async () => {
  closeAll()
  await server.close()
  assert.deepEqual(server.getLogs?.() ?? [], [])
})

suite(async (name) => {
  const storage = await server.getWorker().getDurableObjectStorage('RoomObject', { name })
  return (await storage.exec("SELECT name FROM sqlite_master WHERE name = '_cf_KV'")).length > 0
})

test('a full queue and sealed availability survive hibernation', async () => {
  const card = 'A'.repeat(LIMITS.card)
  const info = 'B'.repeat(LIMITS.media)
  const body = 'C'.repeat(LIMITS.availability)
  const { host, code, id } = await create({ card })
  for (let i = 1; i <= MAX_QUEUE; i++) {
    host.send('enqueue', { info })
    await host.state((s) => s.revision === i)
  }
  host.send('available', { revision: MAX_QUEUE, body })
  await host.state((s) => s.availability[id] === body)
  await server.getWorker().evictDurableObject('RoomObject', { name: code, webSockets: 'hibernate' })
  const { state } = await enter(code).get('welcome')
  assert.equal(state.queue.length, MAX_QUEUE)
  assert.equal(state.revision, MAX_QUEUE)
  assert.ok(state.queue.every((q) => q.info === info && q.card === card && q.by === id))
  assert.equal(state.availability[id], body)
  host.send('end')
  await host.get('bye')
})

test('the room sleeps and wakes up as it was', async () => {
  const { host, code, id } = await create()
  const guest = enter(code)
  await guest.get('welcome')
  host.send('media', { after: 0, info: 'episode1', play: true })
  const waiting = await guest.state((s) => s.phase === 'waiting')
  host.ready(waiting)
  guest.ready(waiting)
  const playing = await host.state((s) => s.phase === 'playing')
  host.send('room', { door: 'ask' })
  await guest.state((s) => s.door === 'ask')
  const friend = enter(code)
  const knock = await host.get('knock')

  await server.getWorker().evictDurableObject('RoomObject', { name: code, webSockets: 'hibernate' })
  guest.ws.send('ping')
  await guest.get('pong')
  guest.send('card', { body: 'bmFtZQ' })
  const awake = await host.state((s) => s.people.some((p) => p.card === 'bmFtZQ'))
  assert.deepEqual([awake.phase, awake.at, awake.host], ['playing', playing.at, id])
  assert.ok(awake.people.every((p) => p.here && p.player === 'ready'))
  host.send('admit', { id: knock.id })
  await friend.get('welcome')

  // Asleep again, and this time what wakes it is someone leaving.
  await server.getWorker().evictDurableObject('RoomObject', { name: code, webSockets: 'hibernate' })
  guest.ws.close()
  await host.state((s) => s.people.some((p) => !p.here))
})
