// The server for a computer of your own.
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { copyFileSync, existsSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { connect } from 'node:net'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { after, before, mock, test } from 'node:test'
import { PROTOCOL } from '../src/protocol.ts'
import { RoomServer } from '../src/rooms.ts'
import { at, Client, closeAll, create, enter, knockHttp, PROOF, suite } from './suite.mjs'

const data = mkdtempSync(join(tmpdir(), 'rooms-'))
const options = { host: '127.0.0.1', port: 0, data, maxRooms: 100, maxConnections: 200 }
const errors = mock.method(console, 'error', () => {})
let server

async function start(changes = {}) {
  server = new RoomServer({ ...options, ...changes })
  const { port, recovered } = await server.listen()
  at.url = `http://127.0.0.1:${port}`
  return recovered
}
async function restart(changes) {
  await server.stop()
  return start(changes)
}
const resume = (code, { id, token }) =>
  new Client(`/v1/rooms/${code}`, { type: 'resume', v: PROTOCOL, id, token })

before(() => start())
after(async () => {
  closeAll()
  await server.stop()
  rmSync(data, { recursive: true })
})

suite((code) => existsSync(join(data, `${code}.json`)))

test('a restart keeps the rooms, and people go back to their places', async () => {
  const { host, code } = await create()
  const guest = enter(code)
  const seats = [await host.get('welcome'), await guest.get('welcome')]
  host.send('media', { after: 0, info: 'episode1', play: true })
  const waiting = await guest.state((s) => s.phase === 'waiting')
  host.ready(waiting)
  guest.ready(waiting)
  const playing = await host.state((s) => s.phase === 'playing')

  assert.ok((await restart()) >= 1)
  for (const client of [host, guest]) {
    assert.equal((await client.closed).code, 1012)
    assert.ok(!client.messages.some((m) => m.type === 'bye'))
  }
  const again = seats.map((seat) => resume(code, seat))
  const [{ state }] = await Promise.all(again.map((c) => c.get('welcome')))
  assert.deepEqual(
    [state.phase, state.at, state.host, state.hold],
    ['playing', playing.at, seats[0].id, playing.hold],
  )
  await again[0].state((s) => s.people.every((p) => p.here))
})

test('files that are not good rooms do not stop the start', async () => {
  const { code } = await create()
  errors.mock.resetCalls()
  writeFileSync(join(data, 'AAAAAAAA.json'), '{"format":1,"sav')
  writeFileSync(join(data, 'BBBBBBBB.json'), '{"format":0,"saved":{}}')
  writeFileSync(join(data, 'CCCCCCCC.json'), '{"format":1,"saved":{"people":7}}')
  // Good, but its writing never finished.
  copyFileSync(join(data, `${code}.json`), join(data, 'DDDDDDDD.json.tmp'))
  writeFileSync(join(data, 'notes.txt'), 'not ours')
  await restart()
  const files = readdirSync(data)
  assert.ok(files.includes(`${code}.json`) && files.includes('notes.txt'))
  assert.ok(!files.some((name) => /^(AAAAAAAA|BBBBBBBB|CCCCCCCC|DDDDDDDD)/.test(name)), String(files))
  assert.equal(errors.mock.callCount(), 2)
  assert.ok(!server.places.has('DDDDDDDD'))
  assert.deepEqual(await knockHttp(`/v1/rooms/${code}`), [101])
})

test('a room that fails ends without taking the others with it', async () => {
  const [broken, fine] = [await create(), await create()]
  errors.mock.resetCalls()
  server.places.get(broken.code).room.receive = () => {
    throw new Error('broken on purpose')
  }
  broken.host.send('card', { body: 'bmFtZQ' })
  assert.equal((await broken.host.get('bye')).reason, 'ended')
  assert.equal(errors.mock.callCount(), 1)
  assert.deepEqual(await knockHttp(`/v1/rooms/${broken.code}`), [404, 'no-room'])
  fine.host.send('card', { body: 'bmFtZQ' })
  await fine.host.state((s) => s.people[0].card === 'bmFtZQ')
})

test('whoever goes quiet is let go, and their place waits for them', async (t) => {
  const { host, code } = await create()
  const guest = enter(code)
  const seat = await guest.get('welcome')
  const stranger = new Client(`/v1/rooms/${code}`)
  await once(stranger.ws, 'open')
  const now = Date.now
  const clock = t.mock.method(Date, 'now', () => now() + 10_000)
  host.ws.send('ping')
  assert.equal((await stranger.get('bye')).reason, 'silent')
  await host.get('pong')
  clock.mock.mockImplementation(() => now() + 55_000)
  // Only the host has pinged in the last 50 seconds.
  host.ws.send('ping')
  assert.equal((await guest.get('bye')).reason, 'silent')
  clock.mock.mockImplementation(() => now() + 55_200)
  host.ws.send('ping')
  await host.state((s) => s.people.some((p) => !p.here))
  assert.equal((await resume(code, seat).get('welcome')).id, seat.id)
})

test('there is a limit for the whole computer and for each network', async () => {
  await restart({ maxRooms: server.places.size + 1 })
  const { code } = await create()
  assert.deepEqual(await knockHttp('/v1/rooms'), [503, 'busy'])
  assert.deepEqual(await knockHttp(`/v1/rooms/${code}`), [101])
  await restart({ maxConnections: 1 })
  const only = new Client(`/v1/rooms/${code}`)
  await once(only.ws, 'open')
  assert.deepEqual(await knockHttp(`/v1/rooms/${code}`), [503, 'busy'])
  await restart()

  const ip = { 'X-Forwarded-For': '203.0.113.9' }
  let entered = 0
  let answer
  while ((answer = await knockHttp(`/v1/rooms/${code}`, ip))[0] === 101 && entered < 40) entered++
  assert.deepEqual([entered, answer], [30, [429, 'slow-down']])

  const other = { 'X-Forwarded-For': '203.0.113.10' }
  const client = new Client(`/v1/rooms/${code}`, { type: 'enter', v: PROTOCOL, proof: PROOF }, other)
  await client.get('welcome')
  const from = server.networks.get('203.0.113.10')
  assert.equal(from.open, 1)
  from.open = 64
  assert.deepEqual(await knockHttp(`/v1/rooms/${code}`, other), [429, 'slow-down'])
  client.ws.close()
  await client.closed
  while (from.open === 64) await new Promise(setImmediate)
  assert.equal(from.open, 63)
})

test('someone who does not read is let go before they fill the memory', async () => {
  const { host, code } = await create()
  const guest = enter(code)
  const { id } = await guest.get('welcome')
  Object.defineProperty(server.places.get(code).named.get(id).ws, 'bufferedAmount', { value: 2 << 20 })
  host.send('card', { body: 'bmFtZQ' })
  assert.equal((await guest.closed).code, 1006)
  await host.state((s) => s.people.some((p) => !p.here))

  // Many short texts take more memory than their length says.
  const other = enter(code)
  const seat = await other.get('welcome')
  const link = server.places.get(code).named.get(seat.id)
  while (link.unread) await new Promise(setImmediate)
  link.unread = 200
  other.ws.send('ping')
  assert.equal((await other.closed).code, 1006)
})

/** A connection that can break the rules that every WebSocket client keeps. */
async function raw(code) {
  const socket = connect(new URL(at.url).port, '127.0.0.1').on('error', () => {})
  socket.setNoDelay(true)
  socket.write(
    `GET /v1/rooms/${code} HTTP/1.1\r\nHost: x\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n` +
      `Sec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n`,
  )
  await once(socket, 'data')
  let heard = Buffer.alloc(0)
  socket.on('data', (data) => (heard = Buffer.concat([heard, data])))
  return {
    socket,
    heard: () => heard,
    /** With a mask of zeros, which leaves the content as it is. */
    frame: (first, content = '') =>
      socket.write(
        Buffer.concat([Buffer.from([first, 0x80 | content.length, 0, 0, 0, 0]), Buffer.from(content)]),
      ),
  }
}
const [TEXT, MORE, PING, PONG] = [0x01, 0x00, 0x89, 0x8a]

test('a message in too many pieces closes the connection', async () => {
  const { code } = await create()
  const pieces = await raw(code)
  pieces.frame(TEXT, '{')
  for (let i = 0; i < 40; i++) pieces.frame(MORE)
  await once(pieces.socket, 'close')
  assert.ok(pieces.heard().includes(Buffer.from([0x88, 2, 1008 >> 8, 1008 & 255])))

  // The beginning of a message of 32 KiB, and then its content byte by byte.
  const { socket } = await raw(code)
  socket.write(Buffer.from([0x81, 0xfe, 0x80, 0, 0, 0, 0, 0]))
  let bytes = 0
  while (!socket.destroyed && bytes < 2000) {
    socket.write('a')
    bytes++
    await new Promise((resolve) => setTimeout(resolve, 1))
  }
  assert.ok(bytes < 2000, 'it still listens')
})

test('control frames count as messages', async () => {
  const { code } = await create()
  const pings = await raw(code)
  pings.frame(PING, 'hi')
  while (!pings.heard().includes('hi')) await once(pings.socket, 'data')
  for (let i = 0; i < 60; i++) pings.frame(i % 2 ? PING : PONG)
  while (!pings.heard().includes('too-fast')) await once(pings.socket, 'data')
  // They were answered until then, and not after.
  assert.ok(pings.heard().toString('latin1').split('\x8a').length < 25)
  pings.socket.destroy()
})

test('broken connections and nonsense do not stop the server', async () => {
  const { host, code } = await create()
  const { port } = new URL(at.url)
  const lines = [
    'GET // HTTP/1.1\r\nHost: x\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n',
    'GET /v1/rooms HTTP/1.1\r\nHost: x\r\nConnection: Upgrade\r\nUpgrade: h2c\r\n\r\n',
    'GET /v1/rooms HTTP/1.1\r\nHost: x\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n',
    '\0\0\0\0\r\n\r\n',
  ]
  for (const line of lines) {
    const socket = connect(port, '127.0.0.1')
    socket.on('error', () => {})
    socket.write(line)
    socket.resume()
    await once(socket, 'close')
  }
  // One that leaves without waiting for the answer, and a message that is too long to be read.
  connect(port, '127.0.0.1')
    .on('error', () => {})
    .end(lines[1])
    .destroy()
  const long = enter(code)
  await long.get('welcome')
  long.ws.send('x'.repeat(40_000))
  assert.equal((await long.closed).code, 1009)
  await host.state((s) => s.people.some((p) => !p.here))
  assert.equal(server.places.size > 0, true)
})

test('it runs as a program, and a sudden end loses nothing', async (t) => {
  const folder = mkdtempSync(join(tmpdir(), 'rooms-'))
  const before = at.url
  t.after(() => (at.url = before))
  async function run() {
    const child = spawn(process.execPath, ['src/node.ts'], {
      cwd: new URL('..', import.meta.url),
      env: { ...process.env, PORT: '0', DATA: folder },
      windowsHide: true,
    })
    t.after(() => child.kill('SIGKILL'))
    const [line] = await once(child.stdout, 'data')
    const [, url, rooms] = /(http:\S+)\. Rooms recovered: (\d+)/.exec(line)
    at.url = url
    return { child, rooms }
  }
  const first = await run()
  assert.equal(first.rooms, '0')
  const { host, code } = await create()
  const seat = await host.get('welcome')
  host.send('media', { after: 0, info: 'episode1' })
  await host.state((s) => s.media)
  // The state goes out just before it is saved, and the next answer, just after.
  host.send('clock', { t0: 1 })
  await host.get('clock')
  first.child.kill('SIGKILL')
  await once(first.child, 'exit')

  const second = await run()
  assert.equal(second.rooms, '1')
  assert.equal((await resume(code, seat).get('welcome')).state.media.info, 'episode1')
  second.child.kill()
  await once(second.child, 'exit')
  rmSync(folder, { recursive: true })
})
