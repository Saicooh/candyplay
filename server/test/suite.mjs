// What any server has to do, whoever runs it: Cloudflare's engine or Node.
import assert from 'node:assert/strict'
import { once } from 'node:events'
import { request } from 'node:http'
import { test } from 'node:test'
import { newCode } from '../src/address.ts'
import { CODE, PROTOCOL } from '../src/protocol.ts'
import { hash } from '../src/room.ts'

export const PROOF = 'p'.repeat(43)
/** Each test file runs in its own process, against one server. */
export const at = { url: '' }
let address = 0
const clients = new Set()
export const closeAll = () => clients.forEach(({ ws }) => ws.close())

/** Each client gets its own address so the limits per network don't mix the tests. */
/** The same address for both servers: one reads what Cloudflare says, and the other its proxy. */
const from = (ip) => ({ 'CF-Connecting-IP': ip, 'X-Forwarded-For': `1.2.3.4, ${ip}` })
const newAddress = () => `10.0.0.${++address}`

export class Client {
  messages = []
  waiting = []
  constructor(path, first, headers = from(newAddress())) {
    this.ws = new WebSocket(new URL(path, at.url).href.replace('http', 'ws'), { headers })
    this.closed = once(this.ws, 'close').then(([event]) => event)
    this.ws.onmessage = ({ data }) => {
      this.messages.push(data === 'pong' ? { type: 'pong' } : JSON.parse(data))
      this.waiting.forEach((check) => check())
    }
    this.ws.onopen = () => first && this.ws.send(JSON.stringify(first))
    clients.add(this)
  }
  send(type, fields = {}) {
    this.ws.send(JSON.stringify({ type, ...fields }))
  }
  /** The first message of that type or types, already here or still to come, that passes the test. */
  async get(type, test = () => true) {
    const find = () => this.messages.find((m) => [type].flat().includes(m.type) && test(m))
    if (find()) return find()
    return new Promise((resolve, reject) => {
      const timeout = setTimeout(
        () => reject(new Error(`No ${type}. Received: ${JSON.stringify(this.messages).slice(-1500)}`)),
        4000,
      )
      this.waiting.push(() => find() && (clearTimeout(timeout), resolve(find())))
    })
  }
  state(test) {
    return this.get('state', (m) => test(m.state)).then((m) => m.state)
  }
  ready({ hold }) {
    this.send('status', { hold, player: 'ready' })
  }
}

export async function create(options = {}) {
  const host = new Client('/v1/rooms', {
    type: 'create',
    v: PROTOCOL,
    lock: hash(PROOF),
    door: 'link',
    ...options,
  })
  const { code, id } = await host.get('welcome')
  return { host, code, id }
}
export const enter = (code, fields = { proof: PROOF }) =>
  new Client(`/v1/rooms/${code}`, { type: 'enter', v: PROTOCOL, ...fields })

/** A handshake whose rejection can be read. */
export async function knockHttp(path, headers = {}) {
  const outgoing = request(new URL(path, at.url), {
    headers: {
      Connection: 'Upgrade',
      Upgrade: 'websocket',
      'Sec-WebSocket-Version': '13',
      'Sec-WebSocket-Key': 'dGhlIHNhbXBsZSBub25jZQ==',
      ...from(newAddress()),
      ...headers,
    },
  }).end()
  return new Promise((resolve, reject) => {
    outgoing.on('error', reject)
    outgoing.on('upgrade', (response, socket) => (socket.destroy(), resolve([response.statusCode])))
    outgoing.on('response', async (response) => {
      const body = Buffer.concat(await response.toArray()).toString()
      resolve([response.statusCode, JSON.parse(body).error])
    })
  })
}

/** `stored` tells whether the server keeps something for that room. */
export function suite(stored) {
  test('only a program that asks for a real room gets through', async () => {
    assert.deepEqual(await (await fetch(new URL('/health', at.url))).json(), {
      ok: true,
      protocol: PROTOCOL,
    })
    assert.equal((await fetch(new URL('/', at.url))).status, 404)
    assert.equal((await fetch(new URL('/v1/rooms', at.url))).status, 426)
    assert.deepEqual(await knockHttp('/v1/rooms', { Origin: 'https://example.com' }), [403, 'browser'])
    assert.deepEqual(await knockHttp('/v1/rooms/nope'), [404, 'no-room'])
    const missing = newCode()
    assert.deepEqual(await knockHttp(`/v1/rooms/${missing}`), [404, 'no-room'])
    assert.equal(await stored(missing), false)
  })

  test('an invitation link opens the same page for every room, and nothing can be sent to it', async () => {
    const ask = (path, options) => fetch(new URL(path, at.url), options)
    const answer = await ask(`/r/${newCode()}`)
    const html = await answer.text()
    assert.equal(answer.status, 200)
    assert.match(answer.headers.get('Content-Type'), /^text\/html/)
    assert.match(answer.headers.get('Content-Security-Policy'), /^default-src 'none';/)
    for (const [name, value] of [
      ['Referrer-Policy', 'no-referrer'],
      ['X-Content-Type-Options', 'nosniff'],
      ['X-Frame-Options', 'DENY'],
      ['X-Robots-Tag', 'noindex'],
    ])
      assert.equal(answer.headers.get(name), value)
    // Links that arrive cut short get it too, and it says so.
    for (const path of ['/r', '/r/', '/r/ABC', '/r/ABCDEFGH/', '/r/ABCDEFGH?from=chat'])
      assert.equal(await (await ask(path)).text(), html, path)
    assert.equal((await ask('/r/ABCDEFGH/more')).status, 404)

    const head = await ask('/r/ABCDEFGH', { method: 'HEAD' })
    assert.deepEqual([head.status, await head.text()], [200, ''])
    assert.equal(head.headers.get('Content-Length'), String(Buffer.byteLength(html)))
    const tag = head.headers.get('ETag')
    for (const known of [tag, `"other", W/${tag}`]) {
      const again = await ask('/r/ABCDEFGH', { headers: { 'If-None-Match': known } })
      assert.deepEqual([again.status, await again.text(), again.headers.get('ETag')], [304, '', tag])
    }
    assert.equal((await ask('/r/ABCDEFGH', { headers: { 'If-None-Match': '"other"' } })).status, 200)
    for (const method of ['POST', 'PUT', 'DELETE', 'OPTIONS']) {
      const refused = await ask('/r/ABCDEFGH', { method })
      assert.deepEqual([refused.status, refused.headers.get('Allow')], [405, 'GET, HEAD'], method)
    }
  })

  test('two people watch an episode together', async () => {
    const { host, code } = await create()
    assert.match(code, CODE)
    const guest = enter(code)
    const { id } = await guest.get('welcome')
    await host.state((s) => s.people.length === 2)
    host.send('media', { after: 0, info: 'episode1', play: true })
    const waiting = await guest.state((s) => s.phase === 'waiting')
    assert.equal(waiting.waitingFor.length, 2)
    host.ready(waiting)
    guest.ready(waiting)
    const [a, b] = await Promise.all([host, guest].map((c) => c.state((s) => s.phase === 'playing')))
    assert.deepEqual(a, b)

    guest.send('clock', { t0: 1234.5, rtt: 40 })
    const { t0, t1 } = await guest.get('clock')
    assert.equal(t0, 1234.5)
    assert.ok(Math.abs(t1 - Date.now()) < 2000)

    guest.send('say', { body: 'c2VhbGVk' })
    assert.deepEqual(await host.get('say'), { type: 'say', from: id, body: 'c2VhbGVk' })
  })

  test('two clients agree on the queue, playback, undo and reconnection', async () => {
    const { host, code } = await create()
    const guest = enter(code, { proof: PROOF, card: 'original' })
    const { id, token } = await guest.get('welcome')
    const breaks = { disconnect: true, close: true, resume: true, seconds: 30 }
    host.send('room', { editors: 'everyone', breaks })
    await guest.state((s) => s.breaks.disconnect)
    guest.send('enqueue', { info: 'episode1' })
    await host.state((s) => s.revision === 1)
    host.send('enqueue', { info: 'episode2' })
    const queued = await guest.state((s) => s.revision === 2)
    assert.deepEqual(queued.queue[0], { id: 1, info: 'episode1', by: id, card: 'original' })
    guest.send('move', { revision: 2, id: 2, index: 0 })
    await host.state((s) => s.revision === 3 && s.queue[0].id === 2)
    guest.send('available', { revision: 3, body: 'both' })
    await host.state((s) => s.availability[id] === 'both')
    host.send('advance', { revision: 3, id: 2, after: 0 })
    const waiting = await guest.state((s) => s.phase === 'waiting')
    assert.deepEqual(waiting.media, { n: 1, info: 'episode2' })
    assert.deepEqual(waiting.availability, {})
    host.ready(waiting)
    guest.ready(waiting)
    await host.state((s) => s.phase === 'playing')
    host.send('pause', { media: 1 })
    const paused = await guest.state((s) => s.phase === 'paused')
    guest.send('seek', { media: 1, position: 55000 })
    const jumped = await host.state((s) => s.undo && s.position === 55000)
    host.send('undo', { media: 1, action: jumped.undo })
    const restored = await guest.state((s) => !s.undo && s.last?.n > jumped.undo)
    assert.equal(restored.position, paused.position)
    host.ready(restored)
    guest.ready(restored)
    host.send('play', { media: 1 })
    await guest.state((s) => s.phase === 'playing' && s.hold === restored.hold)
    guest.ws.close()
    const cut = await host.state((s) => s.returning?.includes(id))
    assert.equal(cut.phase, 'paused')
    host.ready(cut)
    const again = new Client(`/v1/rooms/${code}`, { type: 'resume', v: PROTOCOL, id, token })
    const { state } = await again.get('welcome')
    assert.deepEqual(state.breaks, breaks)
    assert.equal(state.queue[0].id, 1)
    again.ready(state)
    await host.state((s) => s.hold === cut.hold && s.phase === 'playing')
    again.send('remove', { revision: 4, id: 1 })
    await host.state((s) => s.revision === 5 && !s.queue.length)
  })

  test('the host can decide who comes in', async () => {
    const { host, code } = await create({ door: 'ask' })
    const guest = enter(code, { proof: PROOF, card: 'bmFtZQ' })
    const knock = await host.get('knock')
    assert.equal(knock.card, 'bmFtZQ')
    await guest.get('knocking')
    host.send('admit', { id: knock.id })
    await guest.get('welcome')

    const other = enter(code)
    host.send('deny', { id: (await other.get('knocking')).id })
    assert.equal((await other.get('bye')).reason, 'denied')
    assert.equal((await other.closed).code, 4000)
  })

  test('without the whole invitation, the room is as good as gone and the host hears nothing', async () => {
    const { host, code } = await create({ door: 'ask' })
    const stranger = enter(code, { proof: 'x'.repeat(43) })
    assert.equal((await stranger.get('bye')).reason, 'no-room')
    assert.equal((await enter(code, {}).get('bye')).reason, 'invalid')
    const guest = enter(code)
    await guest.get('knocking')
    assert.equal((await host.get('knock')).id, (await guest.get('knocking')).id)
  })

  test('a new connection takes over from the old one', async () => {
    const { host, code } = await create()
    const guest = enter(code)
    const { id, token } = await guest.get('welcome')
    const again = new Client(`/v1/rooms/${code}`, { type: 'resume', v: PROTOCOL, id, token })
    assert.equal((await again.get('welcome')).id, id)
    assert.equal((await guest.get('bye')).reason, 'replaced')
    await guest.closed
    host.send('media', { after: 0, info: 'episode1' })
    const state = await again.state((s) => s.media)
    assert.equal(state.people.length, 2)
    assert.ok(state.people.every((p) => p.here))

    const thief = new Client(`/v1/rooms/${code}`, {
      type: 'resume',
      v: PROTOCOL,
      id,
      token: 'x'.repeat(43),
    })
    assert.equal((await thief.get('bye')).reason, 'no-seat')
    assert.equal(again.ws.readyState, WebSocket.OPEN)
  })

  test('a full door does not keep out those who come back, even all at once', async () => {
    const { host, code } = await create({ door: 'ask' })
    let open = true
    host.ws.addEventListener('message', ({ data }) => {
      const m = data === 'pong' ? {} : JSON.parse(data)
      if (m.type === 'knock' && open) host.send('admit', { id: m.id })
    })
    const seats = [await host.get('welcome')]
    for (let i = 0; i < 11; i++) seats.push(await enter(code).get('welcome'))
    open = false
    const crowd = Array.from({ length: 9 }, () => enter(code))
    const answers = await Promise.all(crowd.map((s) => s.get(['knocking', 'bye'])))
    assert.equal(answers.filter((m) => m.reason === 'full').length, 1)

    const again = seats.map(
      ({ id, token }) => new Client(`/v1/rooms/${code}`, { type: 'resume', v: PROTOCOL, id, token }),
    )
    await Promise.all(again.map((c) => c.get('welcome')))
    await again[0].get('knock')
  })

  test('a crowd that says nothing cannot fill a room', async () => {
    const { host, code } = await create()
    const crowd = Array.from({ length: 32 }, () => new Client(`/v1/rooms/${code}`))
    await Promise.all(crowd.map(({ ws }) => once(ws, 'open')))
    assert.deepEqual(await knockHttp(`/v1/rooms/${code}`), [409, 'full'])
    crowd[0].ws.close()
    await crowd[0].closed
    // The server may see it a moment later than the client.
    let answer
    for (let i = 0; i < 50 && answer?.[0] !== 101; i++) answer = await knockHttp(`/v1/rooms/${code}`)
    assert.deepEqual(answer, [101])
    assert.equal(host.ws.readyState, WebSocket.OPEN)
  })

  test('a room that ends leaves nothing behind', async () => {
    const { host, code } = await create()
    const guest = enter(code)
    await guest.get('welcome')
    assert.equal(await stored(code), true)
    host.send('end')
    assert.equal((await guest.get('bye')).reason, 'ended')
    await guest.closed
    assert.deepEqual(await knockHttp(`/v1/rooms/${code}`), [404, 'no-room'])
    assert.equal(await stored(code), false)
  })

  test('nonsense closes the connection before entering and is ignored after', async () => {
    const { host, code } = await create()
    for (const [first, reason] of [
      [{ type: 'enter', v: PROTOCOL, card: 'a name with spaces' }, 'invalid'],
      [{ type: 'create', v: PROTOCOL, lock: hash(PROOF) }, 'invalid'],
      [{ type: 'enter', v: PROTOCOL + 1 }, 'outdated'],
      [['enter'], 'invalid'],
      [null, undefined],
    ]) {
      const client = new Client(`/v1/rooms/${code}`, first)
      if (reason) assert.equal((await client.get('bye')).reason, reason)
      else client.ws.close()
    }
    for (const text of [
      '',
      '{',
      'null',
      '7',
      '{"type":"__proto__"}',
      '{"type":{"toString":null}}',
      '{"type":"seek","media":1,"position":-1}',
      'x'.repeat(9000),
    ]) {
      host.ws.send(text)
    }
    host.ws.send(new Uint8Array(20))
    host.send('later', {})
    await host.get('error', (m) => m.re === 'later')
    assert.equal(host.messages.filter((m) => m.type === 'error' && m.code === 'invalid').length, 10)
    assert.equal(host.ws.readyState, WebSocket.OPEN)
  })

  test('too much talk is ignored, and a flood closes the connection', async () => {
    const { host, code } = await create()
    const guest = enter(code)
    await guest.get('welcome')
    for (let i = 0; i < 10; i++) guest.send('say', { body: `m${i}` })
    await guest.get('error', (m) => m.code === 'slow-down')
    await host.get('say', (m) => m.body === 'm5')
    assert.ok(host.messages.filter((m) => m.type === 'say').length <= 7)
    for (let i = 0; i < 80; i++) guest.send('clock', { t0: i })
    assert.equal((await guest.get('bye')).reason, 'too-fast')
    await host.state((s) => s.people.some((p) => !p.here))
  })

  test('one network cannot create rooms without end', async () => {
    // The count starts again with each minute of the clock, which can happen halfway through.
    let created = 0
    let answer
    do {
      answer = await knockHttp('/v1/rooms', from(`2001:db8:1:2:aaaa::${created}`))
    } while (answer[0] === 101 && ++created < 25)
    assert.deepEqual(answer, [429, 'slow-down'])
    assert.ok(created >= 10 && created <= 20, String(created))
    assert.deepEqual(await knockHttp('/v1/rooms', from('2001:db8:1:103::1')), [101])
  })
}
