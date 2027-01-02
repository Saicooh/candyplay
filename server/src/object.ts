import { DurableObject } from 'cloudflare:workers'
import {
  allow,
  FORMAT,
  HELLO,
  MAX_STRANGERS,
  newBuckets,
  parse,
  receive,
  SILENT,
  type Buckets,
} from './connection.ts'
import { readFirst, type ByeReason, type ServerMessage } from './protocol.ts'
import { newId, Room, type Guest, type Live, type Outbox, type Saved } from './room.ts'

const KEY = `room-${FORMAT}`
/** Shorter waits use a timer. An alarm survives a restart, but each one costs a row write. */
const TIMER = 30_000
/** A room whose connections all died silently has no events, so it is checked this often. */
const CHECK = 10 * 60_000

/** Travels with the socket, so it survives hibernation. */
interface Badge {
  /** When it connected. */
  at: number
  /** The code of the room that this connection came to create. */
  create?: string
  id?: string
  live?: Live
  guest?: Guest
}
interface Connection {
  ws: WebSocket
  at: number
}

/** One room: joins the rules in `room.ts` to Cloudflare's sockets, storage and alarms. */
export class RoomObject extends DurableObject {
  private room: Room | null = null
  /** People and guests by id. */
  private readonly connections = new Map<string, Connection>()
  private readonly buckets = new WeakMap<WebSocket, Buckets>()
  private timer: ReturnType<typeof setTimeout> | undefined
  private readonly out: Outbox = {
    to: (ids, message) => {
      const text = JSON.stringify(message)
      for (const id of ids) {
        const connection = this.connections.get(id)
        if (connection) send(connection.ws, text)
      }
    },
    drop: (id, reason) => {
      const connection = this.connections.get(id)
      this.connections.delete(id)
      if (connection) dismiss(connection.ws, reason)
    },
  }

  constructor(ctx: DurableObjectState, env: unknown) {
    super(ctx, env as never)
    ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair('ping', 'pong'))
    const saved = ctx.storage.kv.get<Saved>(KEY)
    if (!saved) {
      // A new version woke up in an old room. Without this, its people would stay in a room that never answers.
      for (const ws of ctx.getWebSockets()) if (read(ws)?.id) dismiss(ws, 'ended')
      return
    }
    const live: [string, Live][] = []
    const guests: Guest[] = []
    for (const ws of ctx.getWebSockets()) {
      const badge = read(ws)
      if (!badge?.id) continue
      this.connections.set(badge.id, { ws, at: badge.at })
      if (badge.live) live.push([badge.id, badge.live])
      if (badge.guest) guests.push(badge.guest)
    }
    this.room = Room.load(saved, live, guests, this.out, Date.now())
  }

  /** The worker has already checked that this is a WebSocket request. */
  async fetch(request: Request) {
    const now = Date.now()
    const create = request.headers.get('X-Create')
    const strangers = this.ctx.getWebSockets().filter((ws) => read(ws) && !read(ws)!.id)
    if (create && (this.room || strangers.length)) return refuse(409, 'taken')
    if (!create && !this.room) return refuse(404, 'no-room')
    if (strangers.length >= MAX_STRANGERS) return refuse(409, 'full')

    const { 0: client, 1: server } = new WebSocketPair()
    this.ctx.acceptWebSocket(server)
    server.serializeAttachment({ at: now, ...(create && { create }) } satisfies Badge)
    await this.settle(now)
    return new Response(null, { status: 101, webSocket: client })
  }

  async webSocketMessage(ws: WebSocket, data: string | ArrayBuffer) {
    const now = Date.now()
    const badge = read(ws)
    if (!badge) return
    // First, so that nobody long gone counts as present, not even whoever sent this.
    this.sweep(now)
    if (!read(ws)) return this.settle(now)
    const buckets = this.buckets.get(ws) ?? newBuckets(now)
    this.buckets.set(ws, buckets)
    if (!allow(buckets, 'all', now)) this.expel(ws, badge, 'too-fast', now)
    else {
      const message = parse(typeof data === 'string' ? data : null)
      if (!badge.id) this.greet(ws, badge, message, now)
      else if (this.room)
        receive(this.room, badge.id, message, buckets, now, (answer) => send(ws, JSON.stringify(answer)))
    }
    await this.settle(now)
  }

  async webSocketClose(ws: WebSocket) {
    await this.lose(ws)
  }

  async webSocketError(ws: WebSocket) {
    await this.lose(ws)
  }

  async alarm() {
    if (this.room) await this.settle(Date.now())
    else await this.ctx.storage.deleteAll()
  }

  /** The first message says who is on the other side. */
  private greet(ws: WebSocket, { at, create }: Badge, value: unknown, now: number) {
    const message = readFirst(value)
    if (typeof message === 'string') return dismiss(ws, message)
    if ((message.type === 'create') !== !!create) return dismiss(ws, 'invalid')
    if (message.type === 'create') {
      const id = this.name(ws, at)
      this.room = Room.create(create!, message, id, this.out, now)
      return
    }
    if (!this.room) return dismiss(ws, 'ended')
    if (message.type === 'resume') {
      if (!this.room.recognizes(message.id, message.token)) return dismiss(ws, 'no-seat')
      // The old connection may still look open, and its close must not take them out again.
      this.out.drop(message.id, 'replaced')
      this.name(ws, at, message.id)
      return this.room.resume(message.id, message.token, now)
    }
    // Without the invitation they couldn't read a thing, so there is no reason to bother the host.
    if (!this.room.opens(message.proof)) return dismiss(ws, 'no-room')
    this.room.knock({ id: this.name(ws, at), card: message.card, at: now }, now)
  }

  private name(ws: WebSocket, at: number, id = newId()) {
    this.connections.set(id, { ws, at })
    ws.serializeAttachment({ at, id } satisfies Badge)
    return id
  }

  private async lose(ws: WebSocket) {
    const now = Date.now()
    // The close may arrive long after the computer went to sleep, and what counts is when it was last heard.
    this.sweep(now)
    const badge = read(ws)
    forget(ws)
    if (badge?.id) {
      this.connections.delete(badge.id)
      this.room?.disconnect(badge.id, now)
    }
    await this.settle(now)
  }

  private expel(ws: WebSocket, { id }: Badge, reason: ByeReason, now: number, goneAt = now) {
    dismiss(ws, reason)
    if (!id) return
    this.connections.delete(id)
    this.room?.disconnect(id, now, goneAt)
  }

  /** Closes the connections that stopped answering or never said who they were. */
  private sweep(now: number) {
    for (const ws of this.ctx.getWebSockets()) {
      const badge = read(ws)
      if (!badge) continue
      const seen = this.ctx.getWebSocketAutoResponseTimestamp(ws)?.getTime() ?? badge.at
      if (badge.id ? now - seen > SILENT : now - badge.at >= HELLO)
        this.expel(ws, badge, 'silent', now, seen)
    }
  }

  /** After each event, or when time is up: applies what is due, stores what changed and schedules the next one. */
  private async settle(now: number) {
    this.sweep(now)
    // Something may be due right now, and `deadline` only looks ahead.
    this.room?.tick(now)
    clearTimeout(this.timer)
    const { room } = this
    if (room?.over) {
      this.room = null
      this.connections.clear()
      for (const ws of this.ctx.getWebSockets()) if (read(ws)) dismiss(ws, 'ended')
      await this.ctx.storage.deleteAll()
      return
    }
    if (room?.dirty) {
      this.ctx.storage.kv.put(KEY, room.saved)
      room.dirty = false
    }
    let next = Math.min(room?.deadline(now) ?? Infinity, now + CHECK)
    const watchDrops = room?.saved.breaks.disconnect && room.saved.phase === 'playing'
    for (const ws of this.ctx.getWebSockets()) {
      const badge = read(ws)
      if (badge && !badge.id) next = Math.min(next, badge.at + HELLO)
      // Don't wait up to ten minutes for an idle room to notice a silent player.
      if (watchDrops && badge?.id && room.live.get(badge.id)?.watching) {
        const seen = this.ctx.getWebSocketAutoResponseTimestamp(ws)?.getTime() ?? badge.at
        next = Math.min(next, seen + SILENT + 1)
      }
    }
    for (const [id, { ws, at }] of this.connections) {
      ws.serializeAttachment({
        at,
        id,
        live: room?.live.get(id),
        guest: room?.guests.get(id),
      } satisfies Badge)
    }
    const soon = next - now <= TIMER
    if (soon) this.timer = setTimeout(() => this.settle(Date.now()), Math.max(0, next - now))
    if (!room) return
    // An alarm that comes early does nothing but set the next one, so only a late one is moved.
    const alarm = await this.ctx.storage.getAlarm()
    if (alarm === null || (!soon && next < alarm))
      await this.ctx.storage.setAlarm(Math.max(next, now + TIMER))
  }
}

const read = (ws: WebSocket) => ws.deserializeAttachment() as Badge | null

function send(ws: WebSocket, text: string) {
  try {
    ws.send(text)
  } catch {
    // It is closing, and its close event takes the person out.
  }
}

/** Without a badge, whatever the socket does from now on is ignored. */
function forget(ws: WebSocket) {
  ws.serializeAttachment(null)
  try {
    ws.close()
  } catch {
    // Already closed.
  }
}

function dismiss(ws: WebSocket, reason: ByeReason) {
  send(ws, JSON.stringify({ type: 'bye', reason } satisfies ServerMessage))
  ws.serializeAttachment(null)
  try {
    ws.close(4000, reason)
  } catch {
    // Already closed.
  }
}

export const refuse = (status: number, error: string) => Response.json({ error }, { status })
