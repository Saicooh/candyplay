// The real worker in Cloudflare's own engine, on this computer.
import assert from 'node:assert/strict'
import { after, before, test } from 'node:test'
import { createTestHarness } from 'wrangler'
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
