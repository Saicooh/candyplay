import { listen } from '@tauri-apps/api/event'
import { untrack } from 'svelte'
import { load } from '../discovery/api'
import { locale, t } from '../lib/i18n'
import { readReactions } from '../lib/reactions'
import {
  codeOf,
  crossings,
  describe,
  findRenumbered,
  linkOf,
  readInvite,
  sameEpisode,
  type Control,
  type Door,
  type Invite,
  type View,
} from '../lib/rooms'
import type { Media } from '../lib/types'
import { dialogs, menu } from '../state/dialogs.svelte'
import { library } from '../state/library.svelte'
import { native } from '../state/native'
import { notices } from '../state/notices.svelte'
import { preferences } from '../state/preferences.svelte'
import { room } from '../state/room.svelte'
import { router } from '../state/router.svelte'
import { inspect, needsApp } from './episodes'
import { elsewhere, play, playback, type Start } from './playback.svelte'
import { otherVersion } from './sound'

const reasons = {
  ended: 'room.over.ended',
  expired: 'room.over.expired',
  kicked: 'room.over.kicked',
  denied: 'room.over.denied',
  closed: 'room.over.closed',
  full: 'room.over.full',
  busy: 'room.over.busy',
  outdated: 'room.over.outdated',
  invalid: 'room.over.invalid',
  replaced: 'room.over.replaced',
  unreachable: 'room.over.unreachable',
  'no-room': 'room.over.noRoom',
  'no-seat': 'room.over.noSeat',
  'slow-down': 'room.over.slowDown',
  unanswered: 'room.over.unanswered',
} as const
const refusals = {
  forbidden: 'room.refused.forbidden',
  stale: 'room.refused.stale',
  idle: 'room.refused.idle',
  checking: 'room.refused.checking',
  lost: 'room.refused.lost',
  'queue-full': 'room.refused.queueFull',
  'slow-down': 'room.refused.slowDown',
} as const

/** What can't be seen until the player closes. */
let later = $state('')
const tell = (text: string) => (playback.active ? (later = text) : notices.show(text))

// Coming in and going out

function begin(kind: 'create' | 'join') {
  if (library.sample && !room.simulated) library.toggleSample()
  room.problem = ''
  room.invited = false
  room.entering = kind
  room.taking = true
}
function failed(e: unknown) {
  room.entering = undefined
  room.problem = String(e)
}
export async function createRoom(door: Door, control: Control) {
  if (!room.simulated && needsApp()) return
  begin('create')
  const { card, server, usual } = room
  const own = server === usual ? {} : { server }
  await room.call('room_create', { me: card, door, control, ...own }).catch(failed)
}
export async function joinRoom(invite: Invite) {
  if (!room.simulated && needsApp()) return
  room.wanted = undefined
  begin('join')
  room.draft = codeOf(invite, room.usual)
  // Codes written by hand belong to the server that this person uses.
  const server = invite.server || room.server
  await room.call('room_join', { invite: linkOf({ ...invite, server }), me: room.card }).catch(failed)
}
export async function leaveRoom() {
  await room.call('room_leave').catch(() => {})
  room.receive(null)
}

/** Whether going in with this invitation needs no more questions. */
const known = ({ server }: Invite) => !!preferences.saved.roomName && (!server || server === room.server)
function visit(invite: Invite) {
  router.go('together')
  const link = linkOf(invite)
  if (room.view) {
    const current = readInvite(room.view.link).invite
    if (current?.code === invite.code || room.view.link === link) return
    room.rival = link
    return void dialogs.show('roomChange')
  }
  room.draft = codeOf(invite, room.usual)
  room.problem = ''
  if (known(invite)) void joinRoom(invite)
  else room.invited = true
}
export async function changeRoom() {
  dialogs.close()
  const { invite } = readInvite(room.rival)
  await leaveRoom()
  if (invite) visit(invite)
}
function receiveInvite() {
  const { invite } = readInvite(room.invite)
  room.invite = ''
  if (!invite) return notices.show(t('room.badLink'))
  if (preferences.dirty) router.ask(() => visit(invite), { view: 'together' })
  else visit(invite)
}

// Choosing an episode

/** What this person asked for before knowing that it can't be for everybody. */
export const aside = $state({ start: {} as Start })

/** Everything that plays in a room starts here. False if this one is only for me. */
export function share(m: Media, start: Start) {
  const { copy, n } = room
  // A file that isn't identified yet is only the same as itself.
  const own = (m: Media) => (library.sameEpisode(m) ?? m).id
  const mine = copy && own(copy.media) === own(m)
  if (n && mine && !library.unavailable(m)) {
    open(n, m, start.hidden)
    return true
  }
  // Private playback never tells anyone what it is.
  if (start.hidden || library.unavailable(m)) return false
  if (!room.view?.can || room.view.status === 'lost') {
    aside.start = start
    void dialogs.show('roomAlone', { m })
  } else void propose(m, start)
  return true
}

/** The episode's own position, as if I were going to watch it alone. */
async function startOf(m: Media, { at, restart, after, quiet }: Start) {
  if (at !== undefined) return at
  if (restart || !preferences.saved.resume) return 0
  const point = await otherVersion(m)
  if (!point) return m.watched ? 0 : m.position
  if (point.sure || playback.active) return point.sure ? point.at : 0
  Object.assign(elsewhere, point, { same: { after, quiet } })
}
async function propose(m: Media, start: Start = {}) {
  const { after = room.n ?? 0, quiet } = start
  const waiting = !playback.active
  if (waiting) notices.busy = t('room.choosing')
  let position: number | undefined
  try {
    // The others compare the length with their copy.
    if (!m.duration) await inspect(m)
    position = await startOf(m, { ...start, after })
  } finally {
    if (waiting || !playback.active) notices.busy = ''
  }
  if (position === undefined) return dialogs.show('otherVersion', { m })
  const media = library.find(m.id) ?? m
  const episode = describe(media, room.shelf)
  room.proposal = { media, episode, quiet }
  await room.send({ type: 'media', after, episode, position })
}

/** "Watch together" on an episode: in a new room if there is none. */
export function watchTogether(m: Media) {
  menu.close()
  // An example can't be watched, and playing it says so.
  if (room.on || (m.id < 0 && !room.simulated)) return void play(m)
  if (!room.simulated && needsApp()) return
  router.go('together')
  if (router.view !== 'together' || room.view) return
  room.wanted = m
  if (preferences.saved.roomName && room.server)
    void createRoom(preferences.saved.roomDoor, preferences.saved.roomControl)
}

/** A file picked for this episode is this episode, whatever its name says. */
export async function findFile() {
  const { n } = room
  if (!n || needsApp()) return
  const data = await library.run(t('notices.openingFile'), 'choose', {})
  const media = library.find(data?.opened ?? 0)
  if (media && room.n === n) open(n, media)
}

/** Watch the room's episode, also after having left it. */
export function join() {
  if (!room.n || !room.copy || !room.ready) return
  if (room.unstarted && room.view?.can && !room.view.check) room.starting = room.n
  open(room.n, room.copy.media)
}
function open(n: number, media: Media, hidden = false) {
  room.chosen = { n, id: media.id, hidden }
  room.taking = true
  room.due = n
}

/** What comes after the room's player closes, or nothing if this person left it. */
export function follows(open: number | null, m?: Media): { n?: number; media?: Media } | undefined {
  const { next, asked, view } = room
  room.next = undefined
  room.asked = []
  // It was the room that closed it, so this person is still in for the next episode.
  if (open === null && next && !next.media) return
  if (open === null) {
    // Someone who saw it to the end is still in for the next one.
    const end = view?.episode?.duration
    room.taking = !!end && room.position > end * 0.9
    if (next) void away(false)
  } else if (asked.includes(open)) return next?.n === room.n ? next : undefined
  else if (!room.on) return m && { media: m }
  else if (m) void propose(m)
}
export function leftPlayer() {
  room.taking = false
  void away(false)
}

async function settle(n: number) {
  const { episode } = room.view!
  if (!preferences.saved.metadata || !episode?.anilist) return
  room.looking = true
  try {
    const signal = AbortSignal.timeout(8000)
    const found = await Promise.race([
      findRenumbered(episode, room.shelf, async (id) => (await load('detail', { id }, signal)).Media),
      new Promise<undefined>((done) => setTimeout(done, 8000)),
    ])
    if (found && room.n === n) room.chosen = { n, id: found.media.id }
  } catch {
    // Without AniList, the person can still choose the file.
  } finally {
    if (room.n === n) room.looking = false
  }
}
/** The room has a new episode: open my copy, or say that I'm not coming. */
async function answer(n: number) {
  const { proposal } = room
  const mine = proposal && sameEpisode(proposal.episode, room.view!.episode!) ? proposal : undefined
  Object.assign(room, { answered: n, next: undefined, due: 0, proposal: undefined, looking: false })
  if (mine) {
    room.chosen = { n, id: mine.media.id }
  } else if (!room.copy) await settle(n)
  if (room.n !== n) return
  const { copy, ready } = room
  if (!copy || !ready) {
    if (playback.room) {
      room.next = { n }
      router.go('together')
    }
    return away(true)
  }
  if (playback.room) room.next = { n, media: copy.media }
  // In the waiting room, opening the episode is the way to say that you can start.
  else if (playback.active || mine?.quiet || room.view!.check || !(mine || room.taking))
    return away(false)
  else {
    open(n, copy.media)
    // The room doesn't have to wait for a dialog to close.
    if (dialogs.shown || notices.busy) return away(false)
  }
}
const away = (missing: boolean) => room.send({ type: 'away', missing })

// Everything that happens by itself

export function watchRoom() {
  // Announce only queue entries found locally. A new connection forgets every previous report.
  $effect(() => {
    const report = room.available
    if (!report || room.simulated) return
    // Let consecutive queue changes settle before sending one report for the latest revision.
    const timer = setTimeout(() => void room.send(report), 150)
    return () => clearTimeout(timer)
  })
  $effect(() => {
    const { n, answered, on } = room
    if (on && n && n !== answered && !library.starting) untrack(() => void answer(n))
  })
  $effect(() => {
    const { due, n } = room
    if (!due || playback.active || notices.busy || dialogs.shown) return
    room.due = 0
    room.visited = due
    const copy = untrack(() => room.copy)
    if (due !== n || !copy) return
    const hidden = untrack(() => room.chosen?.n === n && room.chosen.hidden)
    untrack(() => void play(copy.media, { room: n, hidden: hidden || undefined }))
  })
  $effect(() => {
    const { next } = room
    // The player that was opening has to be there to change.
    if (!next || !playback.room || room.watching !== playback.room) return
    const id = next.media?.id
    const ask = () => room.send(id === undefined ? { type: 'close' } : { type: 'open', id })
    if (id !== undefined) room.asked.push(id)
    void ask()
    const again = setInterval(ask, 3000)
    return () => clearInterval(again)
  })
  $effect(() => {
    const { starting, watching } = room
    if (!starting || watching !== starting) return
    room.starting = 0
    if (untrack(() => room.unstarted)) void room.send({ type: 'play' })
  })
  // The player closed before it could change.
  $effect(() => {
    if (playback.room || !room.next) return
    const { n, media } = room.next
    room.next = undefined
    if (media && room.taking && n === room.n) open(n, media)
  })
  $effect(() => {
    if (!room.proposal) return
    const timer = setTimeout(() => {
      room.proposal = undefined
      tell(t('room.refused.lost'))
    }, 10000)
    return () => clearTimeout(timer)
  })
  $effect(() => {
    if (room.view?.status !== 'in' || !room.wanted) return
    const m = untrack(() => room.wanted!)
    room.wanted = undefined
    untrack(() => void propose(m, { quiet: true }))
  })
  $effect(() => {
    if (!room.invite || library.starting || playback.active || notices.busy || dialogs.shown) return
    untrack(receiveInvite)
  })
  $effect(() => {
    if (playback.active || !later) return
    if (router.page !== 'together' || later !== room.problem) notices.show(later)
    later = ''
  })
  let told: boolean | undefined
  $effect(() => {
    const { n, me, view, watching } = room
    const ready = !!n && watching === n
    // Once the room agrees it counts as heard, because with another episode it starts over.
    if (view?.status !== 'in' || !view.check || ready === !!me?.prepared) told = undefined
    else if (ready !== told) void room.send({ type: 'prepared', on: (told = ready) })
  })
  // Anyone can change how the others see them during the room.
  let shown = ''
  $effect(() => {
    const { name, color, picture } = room.card
    const card = JSON.stringify([name, color, picture])
    if (!room.on) shown = ''
    else if (shown && shown !== card && name)
      void room.send({ type: 'card', me: { name, color, picture } })
    if (room.on) shown = card
  })
  $effect(() => {
    const { discord, discordInvite } = preferences.saved
    if (native) void room.call('room_discord', { enabled: discord, on: discordInvite }).catch(() => {})
  })
}

export function connectRoom() {
  if (!native) {
    if (import.meta.env.DEV) void import('../state/roomPreview').then(({ preview }) => preview())
    return () => {}
  }
  const events = [
    listen<View | null>('room', ({ payload }) => {
      const { came, went } = crossings(room.view, payload)
      room.receive(payload)
      // The room's own page shows who is there, and so does the player.
      if (playback.active || router.page === 'together' || !(came.length || went.length)) return
      const names = new Intl.ListFormat(locale).format(came.length ? came : went)
      notices.show(
        t(came.length ? 'room.notice.came' : 'room.notice.went', {
          n: (came.length ? came : went).length,
          names,
        }),
      )
    }),
    listen<{ id: string; url: string }>('room-photo', ({ payload: { id, url } }) => {
      room.photos[id] = url
    }),
    listen<string[]>('room-reactions', ({ payload }) =>
      room.remember({ reactions: readReactions(payload) }),
    ),
    listen<{ reason: string }>('room-over', ({ payload: { reason } }) => {
      if (reason === 'left') return
      const text = t(reasons[reason as keyof typeof reasons] ?? 'room.over.unknown')
      room.receive(null)
      room.problem = text
      // Nobody can use it any more.
      if (reason === 'ended' || reason === 'expired') room.draft = ''
      if (playback.active || router.page !== 'together') tell(text)
    }),
    listen<{ code: string; re: string }>('room-refused', ({ payload: { code, re } }) => {
      if (re === 'media') room.proposal = undefined
      // The player says it by itself. A stale order from here was only late.
      if (playback.room || re === 'available') return
      if (code === 'stale' && re !== 'media') {
        if (['move', 'remove', 'undo', 'advance'].includes(re)) tell(t('room.refused.changed'))
        return
      }
      const host = room.nameOf(room.view?.host)
      tell(t(refusals[code as keyof typeof refusals] ?? 'room.refused.unknown', { host }))
    }),
    listen<{ id: number }>('room-pick', ({ payload: { id } }) => {
      const m = library.find(id)
      if (m && !library.unavailable(m)) void propose(m)
    }),
    listen<{ id: number }>('room-add', ({ payload: { id } }) => {
      const m = library.find(id)
      if (m && playback.room === room.n && room.view?.queue && !library.unavailable(m)) {
        void room.send({ type: 'enqueue', episode: describe(m, room.shelf) })
      }
    }),
    listen<string>('room-invite', ({ payload }) => (room.invite = payload)),
  ]
  void room
    .call<{ server: string | null }>('room_defaults')
    .then(({ server }) => (room.usual = server))
    .catch(() => (room.usual = null))
  void room
    .call<Record<string, string>>('room_photos')
    .then((photos) => Object.assign(room.photos, photos))
    .catch(() => {})
  void room
    .call<View | null>('room_view')
    .then((view) => {
      if (!view) return
      room.receive(view)
      // That one is from the last time that something changed.
      void room.send({ type: 'hello' })
    })
    .catch(() => {})
  // A change of language loads the window again.
  window.addEventListener('pagehide', room.keep)
  return () => {
    window.removeEventListener('pagehide', room.keep)
    events.forEach((f) => f.then((remove) => remove()))
  }
}
/** The invitation that opened Candyplay. */
export const openedWith = () =>
  room.call<string | null>('room_invite').then(
    (invite) => (room.invite = invite ?? ''),
    () => '',
  )
