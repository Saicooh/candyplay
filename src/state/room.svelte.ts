import { invoke } from '@tauri-apps/api/core'
import { untrack } from 'svelte'
import { createSubscriber } from 'svelte/reactivity'
import {
  availableEntries,
  cleanName,
  findCopy,
  placeOf,
  sameLength,
  type Card,
  type Copy,
  type Episode,
  type Order,
  type Queued,
  type Shelf,
  type View,
} from '../lib/rooms'
import type { Media } from '../lib/types'
import { artwork } from './artwork.svelte'
import { library } from './library.svelte'
import type { Settings } from '../lib/settings'
import { preferences } from './preferences.svelte'
import { lists } from './tracking.svelte'

export const colors = {
  '#ff79a6': 'pink',
  '#ff834d': 'orange',
  '#f0bf4c': 'yellow',
  '#5fc781': 'green',
  '#28b5ad': 'turquoise',
  '#6cc5f5': 'skyBlue',
  '#579aff': 'blue',
  '#aa80f6': 'violet',
} as const
const some = Object.keys(colors)[Math.floor(Math.random() * Object.keys(colors).length)]

/** An episode that I chose, until the room answers. */
type Proposal = {
  media: Media
  episode: Episode
  hidden?: boolean
  /** Leave it ready without opening the player, to invite the others first. */
  quiet?: boolean
}
type Chosen = { n: number; id: number; hidden?: boolean }
type Kept = {
  code: string
  draft: string
  taking: boolean
  answered: number
  visited: number
  chosen?: Chosen
}

class Room {
  /** The preview in a browser, where nobody else is at the other end. */
  simulated = $state(false)
  view = $state.raw<View | null>(null)
  /** The usual server of this build. Undefined until Candyplay says it. */
  usual = $state<string | null>()
  server = $derived(preferences.saved.roomServer || this.usual || '')
  on = $derived(this.view?.status === 'in' || this.view?.status === 'lost')
  n = $derived(this.view?.episode?.n)
  watching = $derived(this.view?.watching ?? undefined)
  me = $derived(this.view?.people.find((p) => p.id === this.view?.me))
  hosting = $derived(this.on && this.view?.host === this.view?.me)
  /** The last episode of the room that has played. */
  started = $state(0)
  /** Someone put the episode, and nobody has started it yet. */
  unstarted = $derived(
    this.view?.phase === 'paused' && this.view.last?.kind === 'media' && this.n !== this.started,
  )

  color = $derived(preferences.saved.roomColor || some)
  account = $derived(lists.find((l) => l.user)?.user ?? '')
  card = $derived<Card>({
    name: preferences.saved.roomName,
    color: this.color,
    picture: preferences.saved.roomPhoto || undefined,
  })
  /** The photos that have arrived, by what the cards say. */
  photos = $state<Record<string, string>>({})

  /** The field for the code, and why the last attempt or room ended. */
  draft = $state('')
  problem = $state('')
  /** That invitation came from a link, and this person has to say who they are first. */
  invited = $state(false)
  /** An invitation that waits for its turn, and one that would mean leaving this room. */
  invite = $state('')
  rival = $state('')
  entering = $state<'create' | 'join'>()
  wanted = $state.raw<Media>()

  /** What was being written in the last player of this room, for the next one. */
  unsaid: string | null = null

  /** I came in, or opened the episode, and haven't closed the player. */
  taking = $state(false)
  proposal = $state.raw<Proposal>()
  answered = $state(0)
  /** The episode to open as soon as nothing is in the way. */
  due = $state(0)
  /** The episode that starts for everybody once my player is there. */
  starting = $state(0)
  /** The one that takes the place of the episode that is open. Without a file, the player only closes. */
  next = $state.raw<{ n: number; media?: Media }>()
  /** The local episodes that the open player was told to change to. */
  asked: number[] = []
  /** The copy that this person chose, or the one that was found with other numbers. */
  chosen = $state.raw<Chosen>()
  looking = $state(false)
  /** The last episode of the room that was opened here. */
  visited = $state(0)
  /** The notice about this episode was closed. */
  dismissed = $state(0)

  shelf = $derived<Shelf>({
    series: library.sample && !this.simulated ? [] : library.series,
    about: artwork.of,
    total: (m) => library.totalOf(m.title, m.season),
    unavailable: library.unavailable,
  })
  copy = $derived.by<Copy | undefined>(() => {
    const { n, shelf, chosen } = this
    if (!n) return
    const episode = untrack(() => this.view!.episode!)
    const media = chosen?.n === n ? library.find(chosen.id) : undefined
    return media ? { media, same: sameLength(media, episode) } : findCopy(episode, shelf)
  })
  ready = $derived(!!this.copy && !library.unavailable(this.copy.media))

  // A change to a person's status shouldn't trigger another search of the entire library.
  #line = $state.raw<{ queue: Queued[]; revision: number }>()
  #report = $derived.by(() => {
    if (!this.#line || library.starting || library.sample) return
    const { queue, revision } = this.#line
    const ids = availableEntries(queue, { ...this.shelf, series: library.visible })
    return { type: 'available', revision, ids } as const
  })
  available = $derived.by<Order | undefined>(() => {
    const report = this.#report
    if (!report || !this.view) return
    const known = this.view.availability?.[this.view.me]
    const { ids } = report
    if (known && known.length === ids.length && ids.every((id, i) => known[i] === id)) return
    return report
  })

  call = <T>(command: string, args?: Record<string, unknown>) => invoke<T>(command, args)
  send = (order: Order) => this.call<void>('room_send', { order }).catch(() => {})

  #at = 0
  #tick = createSubscriber((update) => {
    const timer = setInterval(update, 500)
    return () => clearInterval(timer)
  })
  /** Where the room is now, in seconds. It only moves by itself while it is on screen. */
  get position() {
    const { view } = this
    if (!view) return 0
    if (view.phase === 'playing') this.#tick()
    return placeOf(view, (performance.now() - this.#at) / 1000)
  }

  receive(view: View | null) {
    if (
      view?.link !== this.view?.link ||
      view?.revision !== this.view?.revision ||
      view?.status !== this.view?.status
    ) {
      this.#line =
        view?.status === 'in' && view.queue?.length && view.revision !== undefined
          ? { queue: view.queue, revision: view.revision }
          : undefined
    }
    this.#at = performance.now()
    if (view?.me && (view.status === 'in' || view.status === 'lost')) {
      this.entering = undefined
      this.problem = ''
    }
    if (view?.episode && view.phase === 'playing') this.started = view.episode.n
    if (!view) this.#reset()
    else if (view.code && this.#kept?.code === view.code) {
      const { taking, answered, visited, chosen } = this.#kept
      Object.assign(this, { taking, answered, visited, chosen })
      this.#kept = undefined
    }
    this.view = view
  }
  #reset() {
    this.taking = this.looking = false
    this.due = this.starting = this.started = this.answered = this.dismissed = this.visited = 0
    this.proposal = this.next = this.chosen = this.entering = undefined
    this.asked = []
    this.unsaid = null
  }

  /** The room goes on while the window loads again. */
  keep = () => {
    const { draft, taking, answered, visited, chosen } = this
    const code = this.view?.code ?? ''
    const kept: Kept = { code, draft, taking, answered, visited, chosen }
    sessionStorage.setItem('room', JSON.stringify(kept))
  }
  #kept: Kept | undefined = JSON.parse(sessionStorage.getItem('room') ?? 'null') ?? undefined
  constructor() {
    this.draft = this.#kept?.draft ?? ''
  }

  /** Remember it, also in the draft that Settings may have open. */
  remember(changes: Partial<Settings>) {
    Object.assign(preferences.saved, changes)
    if (preferences.draft) Object.assign(preferences.draft, changes)
  }
  /** How the others see me. */
  introduce(card: Card) {
    this.remember({
      roomName: cleanName(card.name),
      roomColor: card.color,
      roomPhoto: card.picture ?? preferences.saved.roomPhoto,
    })
  }
  nameOf = (id: string | null | undefined) => this.view?.people.find((p) => p.id === id)?.name ?? ''
}
export const room = new Room()
