/** Messages between Candyplay and the room server. PROTOCOL.md explains how they are used. */

export const PROTOCOL = 1

/** Longest value of each field, in characters. */
export const LIMITS = { message: 8192, card: 512, media: 2048, say: 2048, hello: 1024, reply: 1024 }
export const MAX_PEOPLE = 16
/** People at the door with the invitation link, and as many again without it. */
export const MAX_GUESTS = 8
/** Seven days, in milliseconds. */
export const MAX_POSITION = 604_800_000

// Codes are read aloud and copied by hand, so they leave out 0/O and 1/I/L.
export const ALPHABET = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789'
export const CODE = /^[A-HJKMNP-Z2-9]{8}$/

export type Control = 'everyone' | 'host'
/** Who gets in without asking the host: nobody, whoever has the invitation link, or the room is closed. */
export type Door = 'ask' | 'link' | 'closed'
export type Player = 'away' | 'loading' | 'ready'
export type Match = 'same' | 'different' | 'missing'
export type Phase = 'idle' | 'paused' | 'waiting' | 'playing'

export type FirstMessage =
  | { type: 'create'; v: number; lock: string; card?: string; control?: Control; door?: Door }
  | { type: 'enter'; v: number; proof?: string; card?: string; hello?: string }
  | { type: 'resume'; v: number; id: string; token: string }

export type RoomMessage =
  | { type: 'status'; hold: number; player: Player; match?: Match }
  | { type: 'play'; media: number; in?: number; force?: boolean }
  | { type: 'pause'; media: number; position?: number }
  | { type: 'seek'; media: number; position: number }
  | { type: 'rate'; media: number; rate: number }
  | { type: 'media'; after: number; info: string; position?: number; play?: boolean }
  | { type: 'check'; on: boolean }
  | { type: 'prepared'; on: boolean }
  | { type: 'say'; body: string }
  | { type: 'card'; body: string }
  | { type: 'admit'; id: string; reply?: string }
  | { type: 'deny' | 'kick' | 'host'; id: string }
  | { type: 'room'; control?: Control; door?: Door }
  | { type: 'end' }
  | { type: 'leave' }

export type ClockMessage = { type: 'clock'; t0: number; rtt?: number }

export interface PersonView {
  id: string
  card: string
  here: boolean
  player: Player
  match?: Match
  prepared: boolean
}
export type ActionKind = 'play' | 'pause' | 'seek' | 'rate' | 'media' | 'stall'
export interface Action {
  /** Grows with each action, so a client can tell two equal ones apart. */
  n: number
  kind: ActionKind
  /** Null when the room did it by itself. */
  by: string | null
  /** Where a seek started, for the undo button. */
  from?: number
}
export interface State {
  host: string
  control: Control
  door: Door
  check: boolean
  media: { n: number; info: string } | null
  phase: Phase
  /** Position at `at`. While playing, it advances from then on. `at` can be in the future. */
  position: number
  at: number
  rate: number
  /** Grows every time the room stops somewhere new. `ready` only counts for the current one. */
  hold: number
  waitingFor: string[]
  last: Action | null
  people: PersonView[]
}

export type ErrorCode =
  'invalid' | 'stale' | 'forbidden' | 'idle' | 'checking' | 'slow-down' | 'unknown-person'
export type ByeReason =
  | 'closed'
  | 'denied'
  | 'ended'
  | 'expired'
  | 'full'
  | 'invalid'
  | 'kicked'
  | 'left'
  | 'no-seat'
  | 'outdated'
  | 'replaced'
  | 'silent'
  | 'too-fast'

export type ServerMessage =
  | {
      type: 'welcome'
      code: string
      id: string
      token: string
      now: number
      reply?: string
      state: State
    }
  | { type: 'state'; state: State }
  | { type: 'knocking'; id: string }
  | { type: 'knock'; id: string; linked: boolean; card?: string; hello?: string }
  | { type: 'knock-over'; id: string }
  | { type: 'say'; from: string; body: string }
  | { type: 'clock'; t0: number; t1: number }
  | { type: 'error'; code: ErrorCode; re: string }
  | { type: 'bye'; reason: ByeReason }

type Fields = Record<string, unknown>
type Rule = (value: unknown) => boolean
const maybe =
  (rule: Rule): Rule =>
  (v) =>
    v === undefined || rule(v)
const oneOf =
  (...values: string[]): Rule =>
  (v) =>
    values.includes(v as string)
const flag: Rule = (v) => typeof v === 'boolean'
const between =
  (min: number, max: number): Rule =>
  (v) =>
    typeof v === 'number' && v >= min && v <= max
const count: Rule = (v) => Number.isSafeInteger(v) && (v as number) >= 0
const position = between(0, MAX_POSITION)
// Only base64url gets through. Most plain titles fail, so a client that forgets to encrypt finds out soon.
const sealed =
  (max: number): Rule =>
  (v) =>
    typeof v === 'string' && v.length <= max && /^[\w-]+$/.test(v)
/** 32 bytes in base64url. */
const key: Rule = (v) => typeof v === 'string' && /^[\w-]{43}$/.test(v)
const person = sealed(32)
const control = oneOf('everyone', 'host')
const door = oneOf('ask', 'link', 'closed')

const FIRST: Record<string, Record<string, Rule>> = {
  create: {
    v: count,
    lock: key,
    card: maybe(sealed(LIMITS.card)),
    control: maybe(control),
    door: maybe(door),
  },
  enter: {
    v: count,
    proof: maybe(key),
    card: maybe(sealed(LIMITS.card)),
    hello: maybe(sealed(LIMITS.hello)),
  },
  resume: { v: count, id: person, token: key },
}
const ROOM: Record<string, Record<string, Rule>> = {
  status: {
    hold: count,
    player: oneOf('away', 'loading', 'ready'),
    match: maybe(oneOf('same', 'different', 'missing')),
  },
  play: { media: count, in: maybe(between(0, 10_000)), force: maybe(flag) },
  pause: { media: count, position: maybe(position) },
  seek: { media: count, position },
  rate: { media: count, rate: between(0.5, 2) },
  media: { after: count, info: sealed(LIMITS.media), position: maybe(position), play: maybe(flag) },
  check: { on: flag },
  prepared: { on: flag },
  say: { body: sealed(LIMITS.say) },
  card: { body: sealed(LIMITS.card) },
  admit: { id: person, reply: maybe(sealed(LIMITS.reply)) },
  deny: { id: person },
  kick: { id: person },
  host: { id: person },
  room: { control: maybe(control), door: maybe(door) },
  end: {},
  leave: {},
}
const CLOCK = { t0: between(0, Number.MAX_SAFE_INTEGER), rtt: maybe(between(0, 60_000)) }

function read(value: unknown, rules: Record<string, Record<string, Rule>>) {
  const fields = value as Fields | null
  const type = typeof fields === 'object' && fields ? fields.type : undefined
  if (typeof type !== 'string' || !Object.hasOwn(rules, type)) return null
  return Object.entries(rules[type]).every(([name, rule]) => rule(fields![name])) ? fields : null
}
export const readFirst = (value: unknown) => read(value, FIRST) as FirstMessage | null
export const readRoom = (value: unknown) => read(value, ROOM) as RoomMessage | null
export const readClock = (value: unknown) => read(value, { clock: CLOCK }) as ClockMessage | null
