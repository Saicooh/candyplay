import { mkdirSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs'
import { createServer, STATUS_CODES, type IncomingMessage } from 'node:http'
import { BlockList, type AddressInfo } from 'node:net'
import { join } from 'node:path'
import type { Duplex } from 'node:stream'
import { WebSocketServer, type WebSocket } from 'ws'
import { network, newCode } from './address.ts'
import {
  allow,
  fill,
  FORMAT,
  HELLO,
  MAX_STRANGERS,
  newBuckets,
  parse,
  receive,
  SILENT,
  take,
  type Bucket,
  type Buckets,
} from './connection.ts'
import { PAGE, page } from './page.ts'
import { CODE, PROTOCOL, readFirst, type ByeReason, type ServerMessage } from './protocol.ts'
import { newId, Room, type Outbox, type Saved } from './room.ts'

/** What each network can do, as in `wrangler.jsonc`. */
const CREATE = { burst: 10, perSecond: 10 / 60 }
const JOIN = { burst: 30, perSecond: 30 / 60 }
/** Connections open at once from one network. */
const MAX_FROM_NETWORK = 64
/** Someone who doesn't read what they are sent must not fill the memory. Each text also costs some, however short. */
const MAX_UNREAD = { bytes: 256 * 1024, texts: 200 }
/** Time for the clients to close their side when the server stops. */
const FAREWELL = 1000

/** Nobody on the internet can connect from these, so it is a proxy, and it says who is behind. */
const PROXIES = new BlockList()
for (const [address, bits] of [
  ['127.0.0.0', 8],
  ['10.0.0.0', 8],
  ['172.16.0.0', 12],
  ['192.168.0.0', 16],
] as const)
  PROXIES.addSubnet(address, bits)
PROXIES.addAddress('::1', 'ipv6')
PROXIES.addSubnet('fc00::', 7, 'ipv6')

export interface Options {
  host: string
  port: number
  /** Folder with one file per room, so they outlive a restart. */
  data: string
  maxRooms: number
  maxConnections: number
}
interface Network {
  create: Bucket
  join: Bucket
  open: number
}
type Refusal = [status: number, error: string]

/** Every room in one process, for a computer of your own. It needs a proxy in front that adds TLS. */
export class RoomServer {
  private readonly options: Options
  private readonly places = new Map<string, Place>()
  private readonly networks = new Map<string, Network>()
  private readonly sockets = new WebSocketServer({
    noServer: true,
    maxPayload: 32 * 1024,
    perMessageDeflate: false,
    // Every piece of an unfinished message costs far more memory than its bytes. Clients send each one whole.
    maxFragments: 16,
    maxBufferedChunks: 64,
    // They count as messages, and so do their answers.
    autoPong: false,
    // The types don't have it yet.
    ...({ closeTimeout: 5000 } as object),
  })
  private readonly http = createServer((request, response) => {
    const path = pathOf(request)
    if (PAGE.test(path)) {
      const { status, headers, body } = page(request.method, request.headers['if-none-match'])
      return response.writeHead(status, headers).end(body)
    }
    const [status, body] =
      path === '/health'
        ? [200, { ok: true, protocol: PROTOCOL }]
        : ROUTE.test(path)
          ? [426, { error: 'not-a-websocket' }]
          : [404, { error: 'not-found' }]
    response.writeHead(status, { 'Content-Type': 'application/json' }).end(JSON.stringify(body))
  })
  private cleaner: ReturnType<typeof setInterval> | undefined

  constructor(options: Options) {
    this.options = options
    this.http.on('upgrade', (request, socket, head) => this.upgrade(request, socket, head))
  }

  /** Recovers the rooms first: a client that found its room missing would not try again. */
  async listen() {
    const { host, port, data } = this.options
    mkdirSync(data, { recursive: true, mode: 0o700 })
    for (const name of readdirSync(data)) this.recover(name)
    const recovered = this.places.size
    this.cleaner = setInterval(() => this.forget(Date.now()), 60_000).unref()
    await new Promise<void>((resolve, reject) => {
      this.http.once('error', reject).listen(port, host, resolve)
    })
    return { port: (this.http.address() as AddressInfo).port, recovered }
  }

  /** The rooms stay in their files, and nobody hears `bye`, so the clients come back. */
  async stop() {
    clearInterval(this.cleaner)
    const closed = new Promise((resolve) => this.http.close(resolve))
    for (const place of this.places.values()) place.stop()
    const late = setTimeout(() => {
      for (const ws of this.sockets.clients) ws.terminate()
      this.http.closeAllConnections()
    }, FAREWELL)
    await closed
    clearTimeout(late)
  }

  private recover(name: string) {
    const [code, extension, ...rest] = name.split('.')
    // Whatever else is in the folder isn't ours.
    if (!CODE.test(code) || extension !== 'json') return
    const file = join(this.options.data, name)
    try {
      const { format, saved } = JSON.parse(readFileSync(file, 'utf8')) as {
        format: number
        saved: Saved
      }
      if (!rest.length && format === FORMAT) return this.open(code, saved)
    } catch (error) {
      console.error('A saved room could not be read, so it ends.', error)
    }
    remove(file)
  }

  private open(code: string, saved?: Saved) {
    const place = new Place(code, this.options.data, () => this.places.delete(code))
    this.places.set(code, place)
    if (saved) place.recover(saved)
    return place
  }

  private upgrade(request: IncomingMessage, socket: Duplex, head: Buffer) {
    socket.on('error', () => socket.destroy())
    const code = ROUTE.exec(pathOf(request))?.[1]
    const from = this.from(request)
    const refusal = this.check(request, code, from)
    if (refusal) return refuse(socket, refusal)
    this.sockets.handleUpgrade(request, socket, head, (ws) => {
      from.open++
      ws.on('close', () => from.open--)
      const place = code ? this.places.get(code)! : this.open(this.freeCode())
      place.connect(ws)
    })
  }

  private check(request: IncomingMessage, code: string | undefined, from: Network): Refusal | undefined {
    if (!ROUTE.test(pathOf(request))) return [404, 'not-found']
    if (request.headers.upgrade?.toLowerCase() !== 'websocket') return [426, 'not-a-websocket']
    // Candyplay sends no Origin. A browser always does, so no website can use its visitors' connections.
    if (request.headers.origin !== undefined) return [403, 'browser']
    const now = Date.now()
    if (
      from.open >= MAX_FROM_NETWORK ||
      !(code ? take(from.join, JOIN, now) : take(from.create, CREATE, now))
    )
      return [429, 'slow-down']
    const { maxRooms, maxConnections } = this.options
    if (this.sockets.clients.size >= maxConnections) return [503, 'busy']
    if (!code) return this.places.size >= maxRooms ? [503, 'busy'] : undefined
    const place = this.places.get(code)
    if (!place?.room) return [404, 'no-room']
    if (place.strangers >= MAX_STRANGERS) return [409, 'full']
  }

  private freeCode() {
    let code = newCode()
    while (this.places.has(code)) code = newCode()
    return code
  }

  private from(request: IncomingMessage) {
    // Without the zone that some local IPv6 addresses carry.
    const peer = (request.socket.remoteAddress ?? '0.0.0.0').split('%')[0]
    const forwarded = String(request.headers['x-forwarded-for'] ?? '')
      .split(',')
      .at(-1)!
      .trim()
    const behind = forwarded && PROXIES.check(peer, peer.includes(':') ? 'ipv6' : 'ipv4')
    const key = network(behind ? forwarded : peer)
    let from = this.networks.get(key)
    if (!from) {
      const now = Date.now()
      from = { create: fill(CREATE, now), join: fill(JOIN, now), open: 0 }
      this.networks.set(key, from)
    }
    return from
  }

  /** After a minute the buckets are full again, so there is nothing to remember about that network. */
  private forget(now: number) {
    for (const [key, { open, create, join }] of this.networks)
      if (!open && now - Math.max(create.at, join.at) > 60_000) this.networks.delete(key)
  }
}

interface Link {
  ws: WebSocket
  /** Texts that are still waiting to go out. */
  unread: number
  sent: () => void
  /** When it connected. */
  at: number
  /** Its last ping. */
  seen: number
  buckets: Buckets
  /** The person or guest, once they have said who they are. */
  id?: string
}

/** One room: joins the rules in `room.ts` to its connections, its file and the time. */
class Place {
  room: Room | null = null
  private readonly code: string
  private readonly file: string
  private readonly closed: () => void
  /** Whatever a connection does after leaving this set is ignored. */
  private readonly links = new Set<Link>()
  private readonly named = new Map<string, Link>()
  private timer: ReturnType<typeof setTimeout> | undefined
  private due = Infinity
  private unsaved = false
  private readonly out: Outbox = {
    to: (ids, message) => {
      const text = JSON.stringify(message)
      for (const id of ids) {
        const link = this.named.get(id)
        if (link) send(link, text)
      }
    },
    drop: (id, reason) => {
      const link = this.named.get(id)
      if (link) this.dismiss(link, reason)
    },
  }

  constructor(code: string, folder: string, closed: () => void) {
    this.code = code
    this.file = join(folder, `${code}.json`)
    this.closed = closed
  }

  get strangers() {
    return [...this.links].filter((link) => !link.id).length
  }

  recover(saved: Saved) {
    this.run((now) => (this.room = Room.load(saved, [], [], this.out, now)))
  }

  connect(ws: WebSocket) {
    const now = Date.now()
    const link: Link = {
      ws,
      unread: 0,
      sent: () => link.unread--,
      at: now,
      seen: now,
      buckets: newBuckets(now),
    }
    const on = (event: (now: number) => void) => {
      if (this.links.has(link)) this.run((now) => this.links.has(link) && event(now))
    }
    ws.on('message', (data, binary) => on((now) => this.hear(link, binary ? null : String(data), now)))
    // Browsers and proxies can send these, but nobody needs many.
    const control = (answer?: Buffer) => (now: number) => {
      if (!allow(link.buckets, 'all', now)) this.expel(link, 'too-fast', now)
      else if (answer && link.unread < MAX_UNREAD.texts) {
        link.unread++
        ws.pong(answer, false, link.sent)
      }
    }
    ws.on('ping', (data) => on(control(data)))
    ws.on('pong', () => on(control()))
    ws.on('close', () => on((now) => this.lose(link, now)))
    // A close always follows.
    ws.on('error', () => {})
    this.links.add(link)
    this.run(() => {})
  }

  stop() {
    clearTimeout(this.timer)
    const links = [...this.links]
    this.links.clear()
    for (const { ws } of links) ws.close(1012)
  }

  /** Every event goes through here. Whatever goes wrong in one room doesn't reach the others. */
  private run(event: (now: number) => void) {
    const now = Date.now()
    try {
      // First, so that nobody long gone counts as present, not even whoever sent this.
      this.sweep(now)
      event(now)
      this.settle(now)
    } catch (error) {
      console.error('A room failed, so it ends.', error)
      this.close()
    }
  }

  private hear(link: Link, text: string | null, now: number) {
    if (!allow(link.buckets, 'all', now)) return this.expel(link, 'too-fast', now)
    if (text === 'ping') {
      link.seen = now
      return send(link, 'pong')
    }
    const message = parse(text)
    if (!link.id) this.greet(link, message, now)
    else
      receive(this.room!, link.id, message, link.buckets, now, (answer) =>
        send(link, JSON.stringify(answer)),
      )
  }

  /** The first message says who is on the other side. */
  private greet(link: Link, value: unknown, now: number) {
    const message = readFirst(value)
    if (typeof message === 'string') return this.dismiss(link, message)
    // Until the room exists, the only one who can be here is whoever came to create it.
    if (!this.room) {
      if (message.type !== 'create') return this.dismiss(link, 'invalid')
      this.room = Room.create(this.code, message, this.name(link), this.out, now)
      return
    }
    if (message.type === 'create') return this.dismiss(link, 'invalid')
    if (message.type === 'resume') {
      if (!this.room.recognizes(message.id, message.token)) return this.dismiss(link, 'no-seat')
      // The old connection may still look open, and its close must not take them out again.
      this.out.drop(message.id, 'replaced')
      this.name(link, message.id)
      return this.room.resume(message.id, message.token, now)
    }
    // Without the invitation they couldn't read a thing, so there is no reason to bother the host.
    if (!this.room.opens(message.proof)) return this.dismiss(link, 'no-room')
    this.room.knock({ id: this.name(link), card: message.card, at: now }, now)
  }

  private name(link: Link, id = newId()) {
    link.id = id
    this.named.set(id, link)
    return id
  }

  private lose(link: Link, now: number, goneAt = now) {
    this.links.delete(link)
    if (!link.id) return
    this.named.delete(link.id)
    this.room?.disconnect(link.id, now, goneAt)
  }

  private dismiss(link: Link, reason: ByeReason) {
    send(link, JSON.stringify({ type: 'bye', reason } satisfies ServerMessage))
    link.ws.close(4000, reason)
    this.links.delete(link)
    if (link.id) this.named.delete(link.id)
  }

  private expel(link: Link, reason: ByeReason, now: number, goneAt = now) {
    this.dismiss(link, reason)
    this.lose(link, now, goneAt)
  }

  /** Closes the connections that stopped answering or never said who they were. */
  private sweep(now: number) {
    for (const link of [...this.links])
      if (link.id ? now - link.seen > SILENT : now - link.at >= HELLO)
        this.expel(link, 'silent', now, link.seen)
  }

  /** After each event, or when time is up: applies what is due, saves what changed and schedules the next one. */
  private settle(now: number) {
    const { room } = this
    // Something may be due right now, and `deadline` only looks ahead.
    room?.tick(now)
    if (room ? room.over : !this.links.size) return this.close()
    if (room?.dirty) this.save(room)
    let next = room?.deadline(now) ?? Infinity
    for (const { id, seen, at } of this.links) next = Math.min(next, id ? seen + SILENT + 1 : at + HELLO)
    // A timer that comes early does nothing but set the next one, so only a late one is moved.
    if (this.due <= next) return
    clearTimeout(this.timer)
    this.due = next
    this.timer = setTimeout(() => {
      this.due = Infinity
      this.run(() => {})
    }, next - now)
  }

  /** With a full disk the room goes on, and tries again with the next event. */
  private save(room: Room) {
    try {
      // A half-written file never takes the place of the good one.
      writeFileSync(`${this.file}.tmp`, JSON.stringify({ format: FORMAT, saved: room.saved }), {
        mode: 0o600,
      })
      renameSync(`${this.file}.tmp`, this.file)
      room.dirty = this.unsaved = false
    } catch (error) {
      if (!this.unsaved) console.error('A room could not be saved.', error)
      this.unsaved = true
    }
  }

  private close() {
    clearTimeout(this.timer)
    for (const link of [...this.links]) this.dismiss(link, 'ended')
    this.closed()
    remove(this.file)
    // Only left behind by a disk that was full.
    if (this.unsaved) remove(`${this.file}.tmp`)
  }
}

function remove(file: string) {
  try {
    rmSync(file, { force: true })
  } catch (error) {
    console.error('An old room could not be deleted.', error)
  }
}

const ROUTE = /^\/v1\/rooms(?:\/([^/]+))?$/
const pathOf = (request: IncomingMessage) => (request.url ?? '').split('?')[0]

function send(link: Link, text: string) {
  const { ws } = link
  if (ws.bufferedAmount > MAX_UNREAD.bytes || link.unread >= MAX_UNREAD.texts) return ws.terminate()
  link.unread++
  ws.send(text, link.sent)
}

function refuse(socket: Duplex, [status, error]: Refusal) {
  const body = JSON.stringify({ error })
  socket.once('finish', () => socket.destroy())
  socket.end(
    `HTTP/1.1 ${status} ${STATUS_CODES[status]}\r\nConnection: close\r\n` +
      `Content-Type: application/json\r\nContent-Length: ${body.length}\r\n\r\n${body}`,
  )
}
