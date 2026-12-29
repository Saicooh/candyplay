import { Room, hash } from '../src/room.ts'
import { readRoom } from '../src/protocol.ts'

export const PROOF = 'p'.repeat(43)

/** A room with a made-up clock. Time only moves with `wait`, which fires whatever was due on the way. */
export class Party {
  now = 1_000_000
  inbox = new Map()
  gone = new Map()
  writes = 0
  serial = 0
  out = {
    to: (id, message) => this.inbox.get(id)?.push(structuredClone(message)),
    drop: (id, reason) => {
      this.gone.set(id, reason)
      this.inbox.delete(id)
    },
  }

  constructor(options = {}) {
    this.inbox.set('host', [])
    this.room = Room.create(
      'ABCDEFGH',
      { lock: hash(PROOF), door: 'link', ...options },
      'host',
      this.out,
      this.now,
    )
    this.save()
  }
  save() {
    if (!this.room.dirty) return
    this.writes++
    this.room.dirty = false
  }
  /** Arrives with the invitation link unless another proof, or null, is given. */
  join(id = `guest${++this.serial}`, { proof = PROOF, ...rest } = {}) {
    this.inbox.set(id, [])
    this.room.knock({ id, linked: this.room.opens(proof ?? undefined), at: this.now, ...rest }, this.now)
    this.save()
    return id
  }
  send(id, type, fields = {}) {
    const message = readRoom({ type, ...fields })
    if (!message) throw new Error(`Invalid message: ${type} ${JSON.stringify(fields)}`)
    this.room.receive(id, message, this.now)
    this.save()
  }
  /** Loses the connection, noticed now or some time later. */
  drop(id, ago = 0) {
    this.inbox.delete(id)
    this.room.disconnect(id, this.now, this.now - ago)
    this.room.tick(this.now)
    this.save()
  }
  back(id, token) {
    if (!this.room.recognizes(id, token)) return false
    this.inbox.set(id, [])
    this.room.resume(id, token, this.now)
    this.save()
    return true
  }
  wait(ms) {
    const end = this.now + ms
    while (!this.room.over) {
      const next = this.room.deadline(this.now)
      if (next > end) break
      this.now = next
      this.room.tick(next)
      this.save()
    }
    this.now = end
  }
  /** Everyone reports the episode as loaded, or only the ones named. */
  ready(...ids) {
    for (const id of ids.length ? ids : [...this.room.live.keys()]) {
      this.send(id, 'status', { hold: this.state.hold, player: 'ready', match: 'same' })
    }
  }
  last(id, type) {
    return this.inbox.get(id)?.findLast((m) => m.type === type)
  }
  errors(id) {
    return (this.inbox.get(id) ?? []).filter((m) => m.type === 'error').map((m) => m.code)
  }
  get state() {
    return this.room.state(this.now)
  }
  get position() {
    return this.room.positionAt(this.now)
  }
}

/** Host and guests watching the first episode, ten seconds in. */
export function watching(guests = 2, options) {
  const party = new Party(options)
  const ids = Array.from({ length: guests }, () => party.join())
  party.send('host', 'media', { after: 0, info: 'episode1', play: true })
  party.ready()
  party.wait(party.state.at - party.now + 10_000)
  return { party, ids }
}
