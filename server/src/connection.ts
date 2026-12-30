/** What `object.ts` (Cloudflare) and `rooms.ts` (a computer of your own) do the same way with each connection. */
import { LIMITS, readClock, readRoom, type ServerMessage } from './protocol.ts'
import type { Room } from './room.ts'

/** Change it when `Saved`, `Live` or `Guest` change shape: old rooms end instead of being misread. */
export const FORMAT = 1
/** A new connection has this long to say who it is. */
export const HELLO = 10_000
/** Clients ping every 20 seconds, so this one is gone even if nobody closed the connection. */
export const SILENT = 50_000
/** Connections that have not said yet who they are. Everybody may come back at once. */
export const MAX_STRANGERS = 32

export interface Rate {
  burst: number
  perSecond: number
}
export interface Bucket {
  left: number
  at: number
}
export type Buckets = Record<keyof typeof RATE, Bucket>
const RATE = { all: { burst: 40, perSecond: 10 }, say: { burst: 6, perSecond: 1 } }

export const fill = ({ burst }: Rate, now: number): Bucket => ({ left: burst, at: now })
export const newBuckets = (now: number): Buckets => ({
  all: fill(RATE.all, now),
  say: fill(RATE.say, now),
})
export const allow = (buckets: Buckets, kind: keyof Buckets, now: number) =>
  take(buckets[kind], RATE[kind], now)

export function take(bucket: Bucket, { burst, perSecond }: Rate, now: number) {
  const refill = (Math.max(0, now - bucket.at) / 1000) * perSecond
  bucket.left = Math.min(burst, bucket.left + refill)
  bucket.at = now
  if (bucket.left < 1) return false
  bucket.left--
  return true
}

export function parse(text: string | null): unknown {
  if (text === null || text.length > LIMITS.message) return null
  try {
    return JSON.parse(text)
  } catch {
    return null
  }
}

/** A message from someone who has already said who they are. */
export function receive(
  room: Room,
  id: string,
  value: unknown,
  buckets: Buckets,
  now: number,
  answer: (message: ServerMessage) => void,
) {
  const clock = readClock(value)
  if (clock) {
    const live = room.live.get(id)
    if (live && clock.rtt !== undefined) live.rtt = clock.rtt
    return answer({ type: 'clock', t0: clock.t0, t1: now })
  }
  const message = readRoom(value)
  // Newer clients may send something this server doesn't know, so it isn't a reason to close.
  if (!message) {
    const type = (value as { type?: unknown } | null)?.type
    return answer({
      type: 'error',
      code: 'invalid',
      re: typeof type === 'string' ? type.slice(0, 32) : '',
    })
  }
  if (message.type === 'say' && !allow(buckets, 'say', now))
    return answer({ type: 'error', code: 'slow-down', re: 'say' })
  room.receive(id, message, now)
}
