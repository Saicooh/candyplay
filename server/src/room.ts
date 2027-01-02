/**
 * The rules of a room, without sockets, timers or storage: every call receives the current time, and
 * whoever owns the room calls `tick` when `deadline` says so. That keeps it testable and lets another
 * host run it.
 *
 * The room owns the clock. Nobody's player is the reference, so one that freezes can't stop the others.
 */
import { createHash, randomBytes } from 'node:crypto'
import { fill, take } from './connection.ts'
import {
  MAX_GUESTS,
  MAX_PEOPLE,
  MAX_POSITION,
  MAX_QUEUE,
  type Action,
  type ActionKind,
  type Breaks,
  type ByeReason,
  type Control,
  type Door,
  type ErrorCode,
  type Match,
  type Phase,
  type Player,
  type Queued,
  type RoomMessage,
  type ServerMessage,
  type State,
} from './protocol.ts'

export const WAIT = {
  /** The room goes on after this long, whoever is missing. */
  seek: 15_000,
  media: 30_000,
  /** How long someone who ran out of time doesn't hold the room again. */
  skip: 60_000,
  /** A dropped connection counts as leaving the player, and the host as absent. */
  gone: 20_000,
  /** A dropped person can come back to their place. */
  seat: 5 * 60_000,
  knock: 2 * 60_000,
  room: 24 * 60 * 60_000,
}
/** Room for the start message to reach everyone before it plays. */
const START = { min: 300, max: 1500, unknown: 300 }
const COUNTDOWN = 3000
const defaultBreaks = (): Breaks => ({ disconnect: false, close: false, resume: true, seconds: 60 })
/** A pause this close to the room's position keeps the frame that the person saw. */
const PAUSE_REACH = 2000
/** A full room answers each jump with sixteen reports, so the others hear about them in groups. */
export const TOGETHER = 100
/** The changes that go out at once. Beyond what people can do by hand, they also go in groups. */
const AT_ONCE = { burst: 20, perSecond: 5 }

interface Person {
  id: string
  card: string
  /** Hash of the token that lets them come back. */
  key: string
  goneAt: number | null
  /** The room doesn't wait for them before this. */
  skipUntil: number
  /** When they last stopped the room by running out of data. */
  stalledAt: number
}
/** What only matters while someone is connected. */
export interface Live {
  player: Player
  /** An initial 'loading' on a new episode doesn't mean the person is watching it. */
  watching?: boolean
  available?: string
  hold: number
  match?: Match
  prepared: boolean
  rtt?: number
}
export interface Guest {
  id: string
  card?: string
  at: number
}
export interface Saved {
  code: string
  born: number
  host: string
  /** Hash of the proof that the invitation link carries. */
  lock: string
  control: Control
  editors: Control
  queue: Queued[]
  revision: number
  breaks: Breaks
  interruption?: { ids: string[]; since: number }
  undo?: { action: number; from: number }
  door: Door
  check: boolean
  media: { n: number; info: string; hold: number } | null
  phase: Phase
  position: number
  at: number
  rate: number
  hold: number
  /** When a waiting room goes on without the people who are missing. */
  until: number
  /** Countdown asked for by whoever pressed play. */
  delay: number
  /** The last time that somebody was at the player. */
  watchedAt: number
  last: Action | null
  people: Person[]
}

export interface Outbox {
  /** To people or guests. They all get the same text, so it is written only once. */
  to(ids: Iterable<string>, message: ServerMessage): void
  drop(id: string, reason: ByeReason): void
}

const secret = () => randomBytes(32).toString('base64url')
export const newId = () => randomBytes(9).toString('base64url')
export const hash = (text: string) => createHash('sha256').update(text).digest('base64url')

export class Room {
  /** Something in `saved` changed and has to be stored. */
  dirty = false
  /** The room has ended and everyone has been told. */
  over = false
  readonly live = new Map<string, Live>()
  readonly guests = new Map<string, Guest>()
  readonly saved: Saved
  private readonly out: Outbox
  /** Something that everybody has to know now. */
  private changed = false
  /** When they have to know the rest, unless something urgent takes it along before. */
  private tellAt = Infinity
  /** Something in `saved` that can wait as long as that. */
  private behind = false
  /** Somebody became the host, or came back as such, and doesn't know who is at the door. */
  private handover = false
  private readonly atOnce = fill(AT_ONCE, 0)

  private constructor(saved: Saved, out: Outbox) {
    this.saved = saved
    this.out = out
  }

  static create(
    code: string,
    {
      lock,
      card = '',
      control = 'everyone',
      door = 'ask',
    }: { lock: string; card?: string; control?: Control; door?: Door },
    id: string,
    out: Outbox,
    now: number,
  ) {
    const saved: Saved = {
      code,
      born: now,
      host: id,
      lock,
      control,
      editors: control,
      queue: [],
      revision: 0,
      breaks: defaultBreaks(),
      door,
      check: false,
      media: null,
      phase: 'idle',
      position: 0,
      at: now,
      rate: 1,
      hold: 0,
      until: 0,
      delay: 0,
      watchedAt: now,
      last: null,
      people: [],
    }
    const room = new Room(saved, out)
    room.seat(id, card, now)
    room.finish(now)
    return room
  }

  /** Rebuilds a room from storage. People without a connection count as dropped from now on. */
  static load(
    saved: Saved,
    live: Iterable<[string, Live]>,
    guests: Iterable<Guest>,
    out: Outbox,
    now: number,
  ) {
    // Rooms and socket attachments from before shared queues keep their original behaviour.
    saved.editors ??= saved.control
    saved.queue ??= []
    saved.revision ??= 0
    saved.breaks ??= defaultBreaks()
    const room = new Room(saved, out)
    for (const [id, state] of live) {
      if (!room.person(id)) continue
      state.watching ??= state.player === 'ready'
      room.live.set(id, state)
    }
    for (const guest of guests) room.guests.set(guest.id, guest)
    for (const person of saved.people) {
      if (room.live.has(person.id) || person.goneAt !== null) continue
      person.goneAt = saved.watchedAt = now
      room.behind = true
      room.later(now)
    }
    return room
  }

  positionAt(now: number) {
    const { phase, position, at, rate } = this.saved
    return phase === 'playing' ? clamp(position + Math.max(0, now - at) * rate) : position
  }

  state(now: number): State {
    const { host, control, door, check, media, phase, position, at, rate, hold, last, people } =
      this.saved
    const { editors, queue, revision, breaks, interruption, undo } = this.saved
    const availability: Record<string, string> = {}
    for (const [id, live] of this.live) if (live.available) availability[id] = live.available
    return {
      host,
      control,
      editors,
      queue,
      revision,
      availability,
      breaks,
      ...(interruption && { returning: interruption.ids }),
      ...(undo && { undo: undo.action }),
      door,
      check,
      media: media && { n: media.n, info: media.info },
      phase,
      position,
      at,
      rate,
      hold,
      waitingFor: phase === 'waiting' ? this.late(now) : [],
      last,
      people: people.map(({ id, card }) => {
        const live = this.live.get(id)
        return {
          id,
          card,
          here: !!live,
          player: live?.player ?? 'away',
          ...(live?.match && { match: live.match }),
          prepared: live?.prepared ?? false,
        }
      }),
    }
  }

  /** Someone at the door, with the right proof. The answer arrives through the outbox. */
  knock(guest: Guest, now: number) {
    const { door } = this.saved
    if (door === 'closed') return this.out.drop(guest.id, 'closed')
    if (door === 'link') this.admit(guest, now)
    else {
      if (this.guests.size >= MAX_GUESTS) return this.out.drop(guest.id, 'full')
      this.guests.set(guest.id, guest)
      this.out.to([guest.id], { type: 'knocking', id: guest.id })
      this.announce(guest)
    }
    this.finish(now)
  }

  /** Whether the proof belongs to this room's invitation. */
  opens(proof: string) {
    return hash(proof) === this.saved.lock
  }

  /** Whether the token belongs to that person's place. */
  recognizes(id: string, token: string) {
    return this.person(id)?.key === hash(token)
  }

  /** The person takes their place back, once the token has been checked. */
  resume(id: string, token: string, now: number) {
    // A change of network can reconnect sooner than the old socket's close or timeout.
    if (this.live.get(id)?.watching && this.saved.breaks.disconnect) this.interrupt(id, now)
    this.person(id)!.goneAt = null
    this.behind = true
    // Loading rather than away: the room must not stop because they have not reported yet.
    this.live.set(id, fresh(this.saved.media ? 'loading' : 'away'))
    this.welcome(id, token, now)
    if (id === this.saved.host) this.changed = this.handover = true
    else this.later(now)
    this.finish(now)
  }

  /**
   * A connection was lost without saying goodbye, perhaps some time ago. Several can be lost at once, so nothing
   * else happens until `tick`: the room must not act on who is left halfway through.
   */
  disconnect(id: string, now: number, goneAt = now) {
    if (this.dequeue(id)) return
    const person = this.person(id)
    const live = this.live.get(id)
    if (!person || !live) return
    if (live.player !== 'away') this.watched(goneAt)
    if (live.watching && this.saved.breaks.disconnect) this.interrupt(id, now)
    this.live.delete(id)
    person.goneAt = goneAt
    this.behind = true
    this.later(now)
  }

  tick(now: number) {
    this.finish(now)
  }

  /** When `tick` has to run next. Only looks ahead, so call it after `tick`. */
  deadline(now: number) {
    const { phase, until, people, born } = this.saved
    const times = [born + WAIT.room, this.tellAt]
    if (this.saved.interruption) times.push(this.breakEnd())
    if (phase === 'waiting') times.push(until)
    for (const { goneAt } of people)
      if (goneAt !== null) times.push(goneAt + WAIT.gone, goneAt + WAIT.seat)
    for (const { at } of this.guests.values()) times.push(at + WAIT.knock)
    return Math.min(...times.filter((t) => t > now))
  }

  receive(id: string, message: RoomMessage, now: number) {
    const live = this.live.get(id)
    if (!live) return
    const refused = this.handle(id, live, message, now)
    if (refused) this.out.to([id], { type: 'error', code: refused, re: message.type })
    this.finish(now)
  }

  private handle(id: string, live: Live, m: RoomMessage, now: number): ErrorCode | undefined {
    const s = this.saved
    switch (m.type) {
      case 'status':
        return this.report(id, live, m, now)
      case 'say':
        this.out.to(this.live.keys(), { type: 'say', from: id, body: m.body })
        return
      case 'card':
        this.person(id)!.card = m.body
        this.dirty = this.changed = true
        return
      case 'prepared':
        if (!s.check || live.prepared === m.on) return
        live.prepared = m.on
        this.changed = true
        return
      case 'leave':
        this.remove(id, now, 'left')
        return
      case 'available':
        if (m.revision !== s.revision || !s.queue.length) return 'stale'
        if (live.available !== m.body) {
          live.available = m.body
          this.later(now)
        }
        return
      case 'enqueue':
      case 'remove':
      case 'move':
        if (id !== s.host && s.editors === 'host') return 'forbidden'
        return this.edit(id, m)
      case 'advance': {
        if (id !== s.host && s.control === 'host') return 'forbidden'
        const item = s.queue.find((item) => item.id === m.id)
        if (!item || m.revision !== s.revision) return 'stale'
        const error = this.change(
          id,
          { type: 'media', info: item.info, after: m.after, play: true },
          now,
        )
        if (error) return error
        return this.edit(id, { type: 'remove', id: m.id, revision: m.revision })
      }
      case 'play':
      case 'pause':
      case 'seek':
      case 'undo':
      case 'rate':
      case 'media':
        if (id !== s.host && s.control === 'host') return 'forbidden'
        return m.type === 'media' ? this.change(id, m, now) : this.command(id, m, now)
    }
    if (id !== s.host) return 'forbidden'
    switch (m.type) {
      case 'check':
        if (!s.media) return 'idle'
        if (s.check === m.on) return
        if (m.on) {
          delete s.interruption
          if (s.phase !== 'paused') this.stop(this.positionAt(now), 'paused')
          this.live.forEach((l) => (l.prepared = false))
        }
        s.check = m.on
        break
      case 'room':
        s.control = m.control ?? s.control
        s.editors = m.editors ?? s.editors
        if (m.breaks) {
          // Forward only validated fields, never arbitrary fields from the sender.
          const {
            disconnect = s.breaks.disconnect,
            close = s.breaks.close,
            resume = s.breaks.resume,
            seconds = s.breaks.seconds,
          } = m.breaks
          s.breaks = { disconnect, close, resume, seconds }
          if (!resume || (!close && !disconnect)) delete s.interruption
        }
        s.door = m.door ?? s.door
        for (const guest of [...this.guests.values()]) {
          if (s.door === 'closed') this.dismiss(guest.id, 'closed')
          else if (s.door === 'link') this.admit(guest, now)
        }
        break
      case 'admit': {
        const guest = this.guests.get(m.id)
        if (!guest) return 'unknown-person'
        this.admit(guest, now)
        break
      }
      case 'deny':
        if (!this.guests.has(m.id)) return 'unknown-person'
        this.dismiss(m.id, 'denied')
        return
      case 'kick':
        if (m.id === id || !this.person(m.id)) return 'unknown-person'
        this.remove(m.id, now, 'kicked')
        // They still have the link, so from now on it isn't enough.
        if (s.door === 'link') s.door = 'ask'
        break
      case 'host':
        if (!this.live.has(m.id)) return 'unknown-person'
        this.appoint(m.id)
        break
      case 'end':
        this.end('ended')
        return
    }
    this.dirty = this.changed = true
  }

  private edit(
    id: string,
    m: Extract<RoomMessage, { type: 'enqueue' | 'remove' | 'move' }>,
  ): ErrorCode | undefined {
    const s = this.saved
    const queue = [...s.queue]
    if (m.type === 'enqueue') {
      if (queue.length >= MAX_QUEUE) return 'queue-full'
      queue.push({ id: s.revision + 1, info: m.info, by: id, card: this.person(id)!.card })
    } else {
      const index = queue.findIndex((item) => item.id === m.id)
      if (m.revision !== s.revision || index < 0) return 'stale'
      const [item] = queue.splice(index, 1)
      if (m.type === 'move') {
        if (m.index > queue.length) return 'invalid'
        if (index === m.index) return
        queue.splice(m.index, 0, item)
      }
    }
    s.queue = queue
    s.revision++
    for (const live of this.live.values()) delete live.available
    this.dirty = this.changed = true
  }

  private command(
    id: string,
    m: Extract<RoomMessage, { type: 'play' | 'pause' | 'seek' | 'undo' | 'rate' }>,
    now: number,
  ): ErrorCode | undefined {
    const s = this.saved
    if (!s.media) return 'idle'
    // A position from the previous episode must never reach this one.
    if (m.media !== s.media.n) return 'stale'
    const at = this.positionAt(now)
    switch (m.type) {
      case 'play':
        if (s.check && id !== s.host) return 'checking'
        if (m.force && id !== s.host) return 'forbidden'
        delete s.interruption
        if (s.phase === 'waiting' && !m.force) return
        if (s.phase === 'playing') {
          // Play again during a countdown means "now". Two people pressing it at once must not delay the start.
          const soon = now + this.lead(now)
          if (m.in || s.at <= soon) return
          s.at = soon
        } else {
          if (s.phase === 'paused') this.waitFor(WAIT.seek, now)
          if (m.force) s.until = now
          s.phase = 'waiting'
          s.delay = Math.round(m.in ?? 0)
        }
        s.check = false
        this.act('play', id)
        return
      case 'pause':
        if (s.interruption) {
          delete s.interruption
          this.act('pause', id)
        }
        if (s.phase === 'paused') return
        this.stop(
          m.position !== undefined && Math.abs(m.position - at) <= PAUSE_REACH ? m.position : at,
          'paused',
        )
        this.act('pause', id)
        return
      case 'undo':
      case 'seek': {
        // A second undo must never undo the first, nor a newer jump.
        if (m.type === 'undo' && s.undo?.action !== m.action) return 'stale'
        const goal = m.type === 'seek' ? m.position : s.undo!.from
        if ((m.type === 'undo' || m.go) && s.phase === 'playing' && s.at <= now) {
          // It has gone on playing while this message was on its way.
          const late = m.type === 'undo' ? 0 : ((this.live.get(id)?.rtt ?? 0) / 2) * s.rate
          Object.assign(s, { position: clamp(goal + late), at: now })
        } else {
          this.stop(goal, s.phase === 'paused' ? 'paused' : 'waiting')
          this.waitFor(WAIT.seek, now)
        }
        this.act('seek', id, at)
        if (m.type === 'undo') delete s.undo
        else s.undo = { action: s.last!.n, from: at }
        return
      }
      case 'rate':
        if (s.rate === m.rate) return
        s.position = at
        if (s.phase === 'playing') s.at = Math.max(s.at, now)
        s.rate = m.rate
        this.act('rate', id)
    }
  }

  private change(
    id: string,
    m: Extract<RoomMessage, { type: 'media' }>,
    now: number,
  ): ErrorCode | undefined {
    const s = this.saved
    // Two people pressing "next" at once ask for the same change, and only the first one counts.
    if (m.after !== (s.media?.n ?? 0)) return 'stale'
    delete s.undo
    delete s.interruption
    this.stop(m.position ?? 0, m.play && !s.check ? 'waiting' : 'paused')
    s.until = now + WAIT.media
    s.media = { n: m.after + 1, info: m.info, hold: s.hold }
    for (const live of this.live.values()) {
      Object.assign(live, { player: 'loading', watching: false, match: undefined, prepared: false })
    }
    for (const person of s.people) person.skipUntil = 0
    this.act('media', id)
  }

  private report(
    id: string,
    live: Live,
    m: Extract<RoomMessage, { type: 'status' }>,
    now: number,
  ): undefined {
    const s = this.saved
    // An older report must not undo a newer 'ready' or pause the room a second time.
    if (!s.media || m.hold < s.media.hold || m.hold < live.hold || m.hold > s.hold) return
    const stalled =
      s.phase === 'playing' && this.isReady(live) && m.player === 'loading' && m.hold === s.hold
    if (live.player === m.player && live.match === m.match && live.hold === m.hold) return
    if (m.player === 'ready') live.watching = true
    if (live.player !== 'away' && m.player === 'away') {
      this.watched(now)
      if (live.watching && s.breaks.close) this.interrupt(id, now)
      live.watching = false
    }
    // Outside a wait, nobody else can see which stop a report belongs to.
    if (live.player !== m.player || live.match !== m.match || s.phase === 'waiting') this.later(now)
    Object.assign(live, { player: m.player, match: m.match, hold: m.hold })
    if (!stalled) return
    const person = this.person(id)!
    // One slow computer can stop the others now and then, not all the time.
    if (this.anyoneReady()) {
      if (this.skipped(id, now)) return
      if (now - person.stalledAt < WAIT.skip) {
        person.skipUntil = now + WAIT.skip
        this.behind = true
        return
      }
    }
    person.stalledAt = now
    this.stop(this.positionAt(now), 'waiting')
    this.waitFor(WAIT.seek, now)
    this.act('stall', id)
  }

  /** Only the first loss stops the clock and starts the timer. A manual pause never resumes by itself. */
  private interrupt(id: string, now: number) {
    const s = this.saved
    if (s.interruption) {
      if (!s.interruption.ids.includes(id)) {
        s.interruption.ids = [...s.interruption.ids, id]
        this.dirty = this.changed = true
      }
    } else if (s.phase === 'playing' || s.phase === 'waiting') {
      this.stop(this.positionAt(now), 'paused')
      if (s.breaks.resume) s.interruption = { ids: [id], since: now }
      this.act('pause', null)
    }
  }

  private breakEnd() {
    return this.saved.interruption!.since + this.saved.breaks.seconds * 1000
  }

  private resumeBreak(now: number) {
    const s = this.saved
    const pending = s.interruption
    if (!pending) return
    const late = pending.ids.filter((id) => {
      const live = this.live.get(id)
      return live ? !this.isReady(live) : !!this.person(id)
    })
    const until = this.breakEnd()
    if (now < until && late.length) {
      if (late.length !== pending.ids.length) {
        pending.ids = late
        this.dirty = this.changed = true
      }
      return
    }
    delete s.interruption
    this.dirty = this.changed = true
    // With nobody ready at the deadline the episode stays paused, even after a late reconnect.
    if (!this.anyoneReady()) return
    s.phase = 'waiting'
    s.until = Math.min(until, now + WAIT.seek)
    this.act('play', null)
  }

  /** For what can reach the others a moment later. */
  private later(now: number) {
    this.tellAt = Math.min(this.tellAt, now + TOGETHER)
  }

  /** Stops the room at a position that everyone has to load again. */
  private stop(position: number, phase: 'paused' | 'waiting') {
    Object.assign(this.saved, { position: clamp(position), phase, delay: 0, hold: this.saved.hold + 1 })
    this.dirty = this.changed = true
  }

  private act(kind: ActionKind, by: string | null, from?: number) {
    this.saved.last = { n: (this.saved.last?.n ?? 0) + 1, kind, by, ...(from !== undefined && { from }) }
    this.dirty = this.changed = true
  }

  /** Somebody was at the player until then. */
  private watched(until: number) {
    this.saved.watchedAt = Math.max(this.saved.watchedAt, until)
    this.behind = true
  }

  /** Never shortens a wait: opening a new episode takes longer than a seek. */
  private waitFor(time: number, now: number) {
    this.saved.until = Math.max(this.saved.until, now + time)
  }

  private isReady(live: Live) {
    return live.player === 'ready' && live.hold === this.saved.hold
  }

  private anyoneReady() {
    return [...this.live.values()].some((l) => this.isReady(l))
  }

  /** People the room is waiting for. With nobody ready, there is no one to go on without them. */
  private late(now: number) {
    const all = !this.anyoneReady()
    return [...this.live]
      .filter(([id, l]) => l.player !== 'away' && !this.isReady(l) && (all || !this.skipped(id, now)))
      .map(([id]) => id)
  }

  private skipped(id: string, now: number) {
    return this.person(id)!.skipUntil > now
  }

  private skipLate(now: number) {
    for (const id of this.late(now)) this.person(id)!.skipUntil = now + WAIT.skip
  }

  private lead(now: number) {
    const rtts = [...this.live]
      .filter(([id]) => !this.skipped(id, now))
      .map(([, l]) => l.rtt ?? START.unknown)
    return Math.round(Math.min(START.max, Math.max(START.min, 1.5 * Math.max(0, ...rtts))))
  }

  /** Applies whatever time or the last event made due, then tells everyone once. */
  private finish(now: number) {
    if (this.over) return
    const s = this.saved
    if (now - s.born >= WAIT.room) return this.end('expired')
    for (const { id, at } of [...this.guests.values()])
      if (now - at >= WAIT.knock) this.dismiss(id, 'expired')
    for (const { id, goneAt } of [...s.people]) {
      if (goneAt !== null && now - goneAt >= WAIT.seat) this.remove(id, now)
    }
    if (this.over) return
    const host = this.person(s.host)
    if (!host || (host.goneAt !== null && now - host.goneAt >= WAIT.gone)) this.succeed()

    this.resumeBreak(now)
    const here = [...this.live.values()]
    const prepared = s.people.every(
      ({ id, goneAt }) => this.live.get(id)?.prepared ?? now - goneAt! >= WAIT.gone,
    )
    if (s.check && here.length > 1 && prepared && here.some((l) => l.player !== 'away')) {
      Object.assign(s, { check: false, phase: 'waiting', delay: COUNTDOWN })
      this.waitFor(WAIT.seek, now)
      this.act('play', null)
    }
    if (s.phase === 'playing' || s.phase === 'waiting') {
      const watching = s.people.some(({ id, goneAt }) => {
        const live = this.live.get(id)
        return live ? live.player !== 'away' : goneAt !== null && now - goneAt < WAIT.gone
      })
      // The episode stays where the last person left it.
      if (!watching) this.stop(this.positionAt(Math.min(now, s.watchedAt)), 'paused')
    }
    if (s.phase === 'waiting' && this.anyoneReady()) {
      if (now >= s.until) this.skipLate(now)
      if (!this.late(now).length) {
        Object.assign(s, {
          phase: 'playing',
          at: now + Math.max(s.delay, this.lead(now)),
          delay: 0,
          until: 0,
        })
        this.dirty = this.changed = true
      }
    }
    if (this.changed && now < this.tellAt && !take(this.atOnce, AT_ONCE, now)) {
      this.behind ||= this.dirty
      this.changed = this.dirty = false
      this.later(now)
    }
    if (!this.changed && now < this.tellAt) return
    this.dirty ||= this.behind
    this.changed = this.behind = false
    this.tellAt = Infinity
    this.out.to(this.live.keys(), { type: 'state', state: this.state(now) })
    if (!this.handover) return
    this.handover = false
    for (const guest of this.guests.values()) this.announce(guest)
  }

  private person(id: string) {
    return this.saved.people.find((p) => p.id === id)
  }

  private announce({ id, card }: Guest) {
    this.out.to([this.saved.host], { type: 'knock', id, ...(card && { card }) })
  }

  private admit(guest: Guest, now: number) {
    const { people } = this.saved
    if (people.length >= MAX_PEOPLE) {
      const [oldest] = people.filter((p) => p.goneAt !== null).sort((a, b) => a.goneAt! - b.goneAt!)
      if (!oldest) return this.dismiss(guest.id, 'full')
      this.remove(oldest.id, now)
    }
    this.dequeue(guest.id)
    this.seat(guest.id, guest.card ?? '', now)
  }

  private seat(id: string, card: string, now: number) {
    const token = secret()
    this.saved.people.push({ id, card, key: hash(token), goneAt: null, skipUntil: 0, stalledAt: 0 })
    // Until they open the episode, the room doesn't wait for them.
    this.live.set(id, fresh('away'))
    this.dirty = this.changed = true
    this.welcome(id, token, now)
  }

  private welcome(id: string, token: string, now: number) {
    const { code } = this.saved
    this.out.to([id], { type: 'welcome', code, id, token, now, state: this.state(now) })
  }

  /** Takes someone out of the queue at the door, and tells the host. */
  private dequeue(id: string) {
    const waiting = this.guests.delete(id)
    if (waiting) this.out.to([this.saved.host], { type: 'knock-over', id })
    return waiting
  }

  private dismiss(id: string, reason: ByeReason) {
    this.out.drop(id, reason)
    this.dequeue(id)
  }

  private remove(id: string, now: number, reason?: ByeReason) {
    const s = this.saved
    const live = this.live.get(id)
    if (live && live.player !== 'away') this.watched(now)
    s.people = s.people.filter((p) => p.id !== id)
    this.live.delete(id)
    if (reason) this.out.drop(id, reason)
    this.dirty = this.changed = true
    if (!s.people.length) return this.end('ended')
    if (id === s.host) this.succeed()
  }

  /** Someone else becomes the host: whoever has been here longest, better with the episode open. */
  private succeed() {
    const here = this.saved.people.filter((p) => this.live.has(p.id))
    const next = here.find((p) => this.live.get(p.id)!.player !== 'away') ?? here[0]
    if (next) this.appoint(next.id)
    else if (!this.person(this.saved.host)) this.appoint(this.saved.people[0].id)
  }

  private appoint(id: string) {
    if (this.saved.host === id) return
    this.saved.host = id
    this.dirty = this.changed = this.handover = true
  }

  private end(reason: ByeReason) {
    if (this.over) return
    this.over = true
    for (const id of [...this.live.keys(), ...this.guests.keys()]) this.out.drop(id, reason)
    this.live.clear()
    this.guests.clear()
  }
}

const fresh = (player: Player): Live => ({ player, hold: 0, prepared: false })
const clamp = (position: number) => Math.min(MAX_POSITION, Math.max(0, Math.round(position)))
