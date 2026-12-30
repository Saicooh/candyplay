import { network, newCode } from './address.ts'
import { refuse, type RoomObject } from './object.ts'
import { PAGE, page } from './page.ts'
import { CODE, PROTOCOL } from './protocol.ts'

export { RoomObject } from './object.ts'

interface Env {
  ROOMS: DurableObjectNamespace<RoomObject>
  CREATE: RateLimit
  JOIN: RateLimit
}

export default {
  async fetch(request, env) {
    const { pathname } = new URL(request.url)
    if (pathname === '/health') return Response.json({ ok: true, protocol: PROTOCOL })
    if (PAGE.test(pathname)) {
      const { status, headers, body } = page(request.method, request.headers.get('If-None-Match'))
      return new Response(body, { status, headers })
    }
    const path = /^\/v1\/rooms(?:\/([^/]+))?$/.exec(pathname)
    if (!path) return refuse(404, 'not-found')
    if (request.headers.get('Upgrade')?.toLowerCase() !== 'websocket')
      return refuse(426, 'not-a-websocket')
    // Candyplay sends no Origin. A browser always does, so no website can use its visitors' connections.
    if (request.headers.has('Origin')) return refuse(403, 'browser')

    const code = path[1]
    const key = network(request.headers.get('CF-Connecting-IP') ?? 'local')
    if (!(await (code ? env.JOIN : env.CREATE).limit({ key })).success) return refuse(429, 'slow-down')
    if (code) return CODE.test(code) ? enter(request, env, code) : refuse(404, 'no-room')

    // Two rooms with the same code are very unlikely, so a second try is enough.
    const first = await enter(request, env, newCode(), true)
    return first.status === 409 ? enter(request, env, newCode(), true) : first
  },
} satisfies ExportedHandler<Env>

function enter(request: Request, env: Env, code: string, create = false) {
  // The client's own headers stay here: the room has no use for its address.
  const headers: Record<string, string> = { Upgrade: 'websocket', ...(create && { 'X-Create': code }) }
  return env.ROOMS.getByName(code).fetch('https://room/', { headers })
}
