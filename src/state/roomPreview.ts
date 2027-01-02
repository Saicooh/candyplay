/** A pretend room for `npm run dev`: add `?room=party` to the address, or any other name in `scenes`. */
import { backdrop } from '../lib/example'
import {
  findCopy,
  MAX_QUEUE,
  type Episode,
  type Knock,
  type Order,
  type Person,
  type Queued,
  type View,
} from '../lib/rooms'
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
const series = backdrop(4)
const episode: Episode = {
  title: series.title,
  season: series.season,
  episode: 7,
  duration: 1420,
  total: 10,
}
const alone: View = {
  status: 'in',
  code: 'ABCD-EFGH-JKMN-PQRS',
  link: `https://${server}/r/ABCDEFGH#JKMNPQRS`,
  me: 'me',
  host: 'me',
  can: true,
  door: 'link',
  control: 'everyone',
  editors: 'everyone',
  queue: [],
  revision: 0,
  breaks: { disconnect: false, close: false, resume: true, seconds: 60 },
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
const queue: View = {
  ...party,
  queue: [ana, beto, me].map((person, index) => ({
    id: index + 1,
    by: person.id,
    name: person.name,
    episode: { ...episode, episode: index + 8 },
  })),
  availability: { me: [1, 2, 3], ana: [1, 2, 3], beto: [1, 2], leo: [] },
  revision: 3,
  undo: 4,
  last: { n: 4, kind: 'seek', by: 'ana' },
}
const scenes: Record<string, View | null> = {
  lobby: null,
  connecting: { ...alone, status: 'connecting', code: '', link: '', me: '', people: [] },
  knocking: { ...alone, status: 'knocking', me: '', people: [] },
  alone,
  party,
  queue,
  returning: {
    ...party,
    phase: 'paused',
    breaks: { disconnect: true, close: true, resume: true, seconds: 60 },
    returning: ['ana', 'beto'],
    people: [
      { ...me, player: 'away' },
      { ...ana, here: false },
      { ...beto, player: 'away' },
    ],
  },
  legacy: { ...party, queue: null, breaks: undefined, editors: undefined },
  readonly: { ...queue, host: 'beto', can: false, control: 'host', editors: 'host' },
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
  guest: { ...alone, host: 'beto', can: false, control: 'host', editors: 'host', people: [beto, me] },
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
  const revision = (view.revision ?? 0) + 1
  const items = [...(view.queue ?? [])]
  function update(queue: Queued[]) {
    const all = queue.map((item) => item.id)
    const mine = queue
      .filter(({ episode }) => {
        const copy = findCopy(episode, room.shelf)
        return copy && !library.unavailable(copy.media)
      })
      .map((item) => item.id)
    return {
      revision,
      queue,
      availability: { me: mine, ana: all, beto: all.filter((id) => id !== 3), leo: [] },
    }
  }
  if ('revision' in order && order.revision !== view.revision) return {}
  switch (order.type) {
    case 'enqueue': {
      if (items.length >= MAX_QUEUE) return {}
      return update([
        ...items,
        { id: revision, by: view.me, name: room.me!.name, episode: order.episode },
      ])
    }
    case 'remove':
    case 'move':
    case 'advance': {
      const at = items.findIndex((item) => item.id === order.id)
      if (at < 0) return {}
      const [item] = items.splice(at, 1)
      if (order.type === 'move') items.splice(order.index, 0, item)
      if (order.type !== 'advance') return update(items)
      const next = change(view, { type: 'media', episode: item.episode, after: order.after })
      // Show the new episode in the browser without trying to start a player.
      room.answered = next.episode!.n
      return { ...next, ...update(items) }
    }
    case 'undo':
      return { undo: null, position: 429, last: { n: order.action + 1, kind: 'undo', by: view.me } }
    case 'media': {
      const n = (view.episode?.n ?? 0) + 1
      const position = order.position ?? 0
      const people = view.people.map((p) => ({ ...p, player: 'ready' as const, match: 'same' as const }))
      const last = { n, kind: 'media', by: 'me' }
      return {
        episode: { ...order.episode, n },
        phase: 'paused',
        position,
        people,
        last,
        returning: [],
        undo: null,
      }
    }
    case 'away':
      return { people: view.people.map((p) => (p.id === 'me' ? { ...p, player: 'away' } : p)) }
    case 'play':
    case 'force':
      return { phase: 'playing', waiting: [], returning: [], check: false }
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
      return { host: order.id, can: view.control === 'everyone' }
    case 'check':
      return { check: order.on }
    case 'room':
      return {
        door: order.door ?? view.door,
        control: order.control ?? view.control,
        editors: order.editors ?? view.editors,
        breaks: view.breaks && { ...view.breaks, ...order.breaks },
      }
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
    const control = args.control === 'host' ? 'host' : 'everyone'
    if (room.view) room.receive({ ...alone, control, editors: control, people: [{ ...me, ...card }] })
  }
  if (command !== 'room_send' || !room.view) return
  const order = args.order as Order
  await pause(120)
  const { view, position } = room
  if (!view) return
  if (order.type === 'end') return room.receive(null)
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
  if (wanted.has('wanted')) room.wanted = library.series[0].current
  if (wanted.has('invited')) room.invite = alone.link
  if (!view) return
  room.answered = view.episode?.n ?? 0
  room.receive(view)
  const dialog = wanted.get('dialog') as typeof dialogs.name
  if (dialog) void dialogs.show(dialog, { person: ana, m: library.series[0].current })
}
