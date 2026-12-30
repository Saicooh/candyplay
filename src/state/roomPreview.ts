/** A pretend room for `npm run dev`: add `?room=party` to the address, or any other name in `scenes`. */
import { names } from '../lib/example'
import type { Episode, Knock, Order, Person, View } from '../lib/rooms'
import { dialogs } from './dialogs.svelte'
import { library } from './library.svelte'
import { preferences } from './preferences.svelte'
import { room } from './room.svelte'
import { router } from './router.svelte'

const server = 'rooms.example.org'
const person = (id: string, name: string, color: string, about: Partial<Person> = {}): Person => ({
  id,
  name,
  color,
  here: true,
  prepared: false,
  player: 'ready',
  match: 'same',
  ...about,
})
const me = person('me', 'Caro', '#ff79a6')
const ana = person('ana', 'Ana', '#5fc781')
const beto = person('beto', 'Beto', '#579aff')
const others = [
  ana,
  beto,
  person('mika', 'ミカ', '#f0bf4c', { match: 'different' }),
  person('leo', 'Leonardo de la Fuente', '#aa80f6', { player: 'away', match: 'missing' }),
]
const episode: Episode = { title: names[0], season: 2, episode: 7, duration: 1420, total: 10 }
const alone: View = {
  status: 'in',
  code: 'ABCD-EFGH-JKMN-PQRS',
  link: `https://${server}/r/ABCDEFGH#JKMNPQRS`,
  me: 'me',
  host: 'me',
  can: true,
  door: 'link',
  control: 'everyone',
  check: false,
  episode: null,
  phase: 'idle',
  position: 0,
  rate: 1,
  waiting: [],
  people: [me],
  knocks: [],
  last: null,
  watching: null,
}
const party: View = {
  ...alone,
  episode: { ...episode, n: 3 },
  phase: 'playing',
  position: 751,
  people: [{ ...me, player: 'away' }, ...others],
  last: { n: 3, kind: 'media', by: 'beto' },
}
const knock: Knock = { id: 'sara', name: 'Sara', color: '#28b5ad' }
const scenes: Record<string, View | null> = {
  lobby: null,
  connecting: { ...alone, status: 'connecting', code: '', link: '', me: '', people: [] },
  knocking: { ...alone, status: 'knocking', me: '', people: [] },
  alone,
  party,
  waiting: {
    ...party,
    phase: 'waiting',
    waiting: ['beto', 'ana'],
    people: party.people.map((p) =>
      p.id === 'beto' || p.id === 'ana' ? { ...p, player: 'loading' } : p,
    ),
  },
  knock: { ...party, phase: 'paused', people: [party.people[0], ana, beto], knocks: [knock] },
  missing: {
    ...party,
    host: 'beto',
    can: false,
    control: 'host',
    episode: { title: 'Dungeon Meshi', season: 1, episode: 12, duration: 1481, n: 3 },
  },
  lost: { ...party, status: 'lost', phase: 'paused' },
  guest: { ...alone, host: 'beto', can: false, control: 'host', people: [beto, me] },
  check: {
    ...party,
    check: true,
    phase: 'paused',
    position: 0,
    people: party.people.map((p) => ({
      ...p,
      player: 'away',
      match: undefined,
      prepared: p.id === 'ana',
    })),
  },
}
const pause = (ms: number) => new Promise((done) => setTimeout(done, ms))

/** What the server would do with each order. */
function change(view: View, order: Order): Partial<View> {
  const without = (id: string) => view.people.filter((p) => p.id !== id)
  switch (order.type) {
    case 'media': {
      const n = (view.episode?.n ?? 0) + 1
      const position = order.position ?? 0
      const people = view.people.map((p) => ({ ...p, player: 'ready' as const, match: 'same' as const }))
      const last = { n, kind: 'media', by: 'me' }
      return { episode: { ...order.episode, n }, phase: 'paused', position, people, last }
    }
    case 'away':
      return { people: view.people.map((p) => (p.id === 'me' ? { ...p, player: 'away' } : p)) }
    case 'play':
    case 'force':
      return { phase: 'playing', waiting: [], check: false }
    case 'pause':
      return { phase: 'paused' }
    case 'admit':
    case 'deny': {
      const guest = view.knocks.find((k) => k.id === order.id)!
      const { id, name, color } = guest
      const knocks = view.knocks.filter((k) => k !== guest)
      if (order.type === 'deny') return { knocks }
      return { knocks, people: [...view.people, person(id, name, color, { player: 'away' })] }
    }
    case 'kick':
      return { people: without(order.id) }
    case 'host':
      return { host: order.id }
    case 'check':
      return { check: order.on }
    case 'room':
      return { door: order.door ?? view.door, control: order.control ?? view.control }
    case 'card':
      return { people: view.people.map((p) => (p.id === 'me' ? { ...p, ...order.me } : p)) }
  }
  return {}
}
async function call(command: string, args: Record<string, unknown> = {}) {
  if (command === 'room_create' || command === 'room_join') {
    const { card } = room
    room.receive(scenes.connecting)
    await pause(900)
    if (room.view) room.receive({ ...alone, people: [{ ...me, ...card }] })
  }
  if (command !== 'room_send' || !room.view) return
  const order = args.order as Order
  const { view, position } = room
  await pause(120)
  if (order.type === 'end') return room.receive(null)
  if (order.type === 'say' || order.type === 'react') {
    const { name, color } = view.people.find((p) => p.id === 'me')!
    const what = order.type === 'say' ? { text: order.text } : { react: order.kind }
    return room.hear({ from: 'me', name, color, at: Date.now(), ...what }, true)
  }
  room.receive({ ...view, position, ...change(view, order) })
}

export function preview() {
  const wanted = new URLSearchParams(location.search)
  const scene = wanted.get('room')
  room.usual = scene === 'serverless' ? null : server
  if (scene === null) return
  room.simulated = true
  room.call = call as typeof room.call
  if (!library.sample && !wanted.has('empty')) library.toggleSample()
  if (!preferences.saved.roomName && !wanted.has('new')) room.introduce(me)
  router.go((wanted.get('at') as typeof router.view) ?? 'together')
  const view = scenes[scene]
  if (!view) return
  // The first view has no news. The next one brings what happened meanwhile.
  room.receive({ ...view, people: view.people.slice(0, 2), episode: null })
  room.answered = view.episode?.n ?? 0
  if (view.people.length > 2) {
    const says = (who: Person, what: { text: string } | { react: 'heart' | 'laugh' | 'fire' }) =>
      room.hear({ from: who.id, name: who.name, color: who.color, at: Date.now(), ...what }, true)
    room.receive({ ...view, episode: null })
    says(ana, { text: '¿Ya están todos?' })
    says(beto, { text: 'Sí, dale' })
    says(beto, { text: 'Me quedé en el 6, así que justo' })
    room.receive(view)
    says(me, { text: 'Esta escena es preciosa' })
    says(ana, { react: 'heart' })
    says(beto, { react: 'fire' })
    says(ana, { react: 'heart' })
    says(ana, { text: 'No puedo con la música' })
  } else room.receive(view)
  if (wanted.has('unread')) room.unread = 2
  const dialog = wanted.get('dialog') as typeof dialogs.name
  if (dialog) void dialogs.show(dialog, { person: ana, m: library.series[0].current })
}
