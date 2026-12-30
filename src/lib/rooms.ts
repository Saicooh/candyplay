import type { Detail } from '../discovery/anime.ts'
import { seasonIds } from './activity.ts'
import type { Anime } from './artwork.ts'
import { related } from './parts.ts'
import { key } from './titles.ts'
import type { Media, Series } from './types.ts'

export type Card = { name: string; color: string }
export type Door = 'ask' | 'link' | 'closed'
export type Control = 'everyone' | 'host'
export type Reaction = 'heart' | 'laugh' | 'wow' | 'cry' | 'fire' | 'clap'
/** What the others need to find their own copy. Season 0 holds the specials. */
export type Episode = {
  title: string
  season: number
  episode: number
  anilist?: number
  mal?: number
  names?: string[]
  duration?: number
  total?: number
}
export type Person = Card & {
  id: string
  here: boolean
  prepared: boolean
  player: 'away' | 'loading' | 'ready'
  match?: 'same' | 'different' | 'missing'
}
export type Knock = Card & { id: string }
export type View = {
  status: 'connecting' | 'knocking' | 'in' | 'lost'
  code: string
  link: string
  me: string
  host: string
  can: boolean
  door: Door
  control: Control
  check: boolean
  episode: (Episode & { n: number }) | null
  phase: 'idle' | 'paused' | 'waiting' | 'playing'
  position: number
  rate: number
  waiting: string[]
  people: Person[]
  knocks: Knock[]
  last: { n: number; kind: string; by: string | null } | null
  watching: number | null
}
export type Order =
  | { type: 'media'; after: number; episode: Episode; position?: number }
  | { type: 'away'; missing: boolean }
  | { type: 'open'; id: number }
  | { type: 'play' | 'force' | 'pause' | 'end' | 'close' | 'hello' }
  | { type: 'say'; text: string }
  | { type: 'react'; kind: Reaction }
  | { type: 'check' | 'prepared'; on: boolean }
  | { type: 'admit' | 'deny' | 'kick' | 'host'; id: string }
  | { type: 'room'; door?: Door; control?: Control }
  | { type: 'card'; me: Card }
export type Said = Card & { from: string; text?: string; react?: Reaction; at: number }

export const reactions: Record<Reaction, string> = {
  heart: '❤️',
  laugh: '😂',
  wow: '😮',
  cry: '😭',
  fire: '🔥',
  clap: '👏',
}
export const NAME = 24
export const MESSAGE = 300
export const validColor = (text: unknown) => typeof text === 'string' && /^#[0-9a-f]{6}$/i.test(text)
/** The same rules as in `room/view.rs`. */
const INVISIBLE = /[\p{Cc}\u200b\u200e\u200f\u202a-\u202e\u2060-\u206f\ufeff]/gu
export function cleanName(text: string) {
  const line = text.replace(/\s+/g, ' ').replace(INVISIBLE, '').trim()
  return [...line].slice(0, NAME).join('').trimEnd()
}

// Invitations

export type Invite = { server: string; code: string; secret: string }
/** Name and port of a server, also from a pasted address. Undefined if it isn't one. */
export function serverName(text: string) {
  const name = text
    .trim()
    .toLowerCase()
    .replace(/^(https?|wss?):\/\//, '')
    .replace(/\/+$/, '')
  const [, host, port] = name.match(/^([a-z0-9][a-z0-9.-]*)(?::(\d{1,5}))?$/) ?? []
  if (!host || host.length > 253 || host.split('.').some((part) => !part || part.startsWith('-'))) return
  return port && !(Number(port) > 0 && Number(port) < 65536) ? undefined : name
}
const LETTERS = 'A-HJKMNP-Z2-9'
const code = new RegExp(`^[${LETTERS}]{16}$`)
const address = new RegExp(
  `(?:https?://([^\\s/@]+)/r/|candyplay://join/([^\\s/@]+)/)([${LETTERS}]{8})/?(?:\\?[^\\s#]*)?(?:#|%23)([${LETTERS}]{8})(?![a-z0-9])`,
  'i',
)
export const typed = (text: string) => text.replace(/[\s\p{Pd}]/gu, '').toUpperCase()
export const groups = (code: string) => code.match(/.{1,4}/g)?.join('-') ?? ''

/** `server` is empty in a code written by hand. A link can come inside a longer message. */
export function readInvite(text: string): {
  invite?: Invite
  problem?: 'link' | 'letters' | 'long' | 'short'
} {
  const link = text.match(address)
  if (link) {
    const server = serverName(link[1] ?? link[2])
    if (!server) return { problem: 'link' }
    return { invite: { server, code: link[3].toUpperCase(), secret: link[4].toUpperCase() } }
  }
  if (/[/#:]/.test(text)) return { problem: 'link' }
  const all = typed(text)
  if (code.test(all)) return { invite: { server: '', code: all.slice(0, 8), secret: all.slice(8) } }
  if (new RegExp(`[^${LETTERS}]`).test(all)) return { problem: 'letters' }
  return { problem: all.length > 16 ? 'long' : 'short' }
}
export const linkOf = ({ server, code, secret }: Invite) =>
  server ? `https://${server}/r/${code}#${secret}` : groups(code + secret)
export const serverOf = (view: View) => readInvite(view.link).invite?.server ?? ''

// Finding the same episode in another library

/** What this library knows about its files. */
export type Shelf = {
  series: Series[]
  about: (m: Media) => Anime | undefined | null
  total: (m: Media) => number
  unavailable: (m: Media) => boolean
}
export type Copy = { media: Media; same: boolean }

const DIGITS = '一二三四五六七八九'
const marks = [
  /[\s:,-]+(?:season|temporada|saison|staffel|s)\s*(\d{1,2})$/i,
  /[\s:,-]+(\d{1,2})(?:st|nd|rd|th)\s+season$/i,
  /[\s:,-]+(\d{1,2})[ªa.]\s*temporada$/i,
  /\s*第([\d一二三四五六七八九])期$/,
  /\s(II|III|IV)$/,
]
/** "Name 2nd Season" is season 2 of "Name". */
function split(name: string) {
  const text = name.normalize('NFKC').trim()
  for (const mark of marks) {
    const found = text.match(mark)
    if (!found?.index) continue
    const n = found[1]
    const season = Number(n) || DIGITS.indexOf(n) + 1 || ['II', 'III', 'IV'].indexOf(n) + 2
    return { name, base: text.slice(0, found.index), season }
  }
  return { name, base: name, season: 0 }
}
/** Every name of a season, written the same way whether it is its own series or part of a longer one. */
function placesOf(title: string, names: string[], season: number) {
  const all = [title, ...names].map(split)
  const own = (season === 1 && all.find((n) => n.season)?.season) || season
  return new Set(
    all.flatMap((n) => {
      const name = key(n.season === own ? n.base : n.name)
      return name ? [name + '/' + own] : []
    }),
  )
}
const namesOf = (m: Media, about?: Anime | null) => [
  ...(about ? [about.title, ...about.aliases, about.native] : []),
  ...(m.sample?.aliases ?? []),
]

export function describe(m: Media, shelf: Shelf): Episode {
  const about = shelf.about(m)
  const { anilist, mal } = seasonIds(about)
  const known = new Set([key(m.title)])
  const names = namesOf(m, about).filter((name) => {
    const k = key(name ?? '')
    return k && !known.has(k) && known.add(k)
  })
  const total = shelf.total(m) || about?.episodes
  return {
    title: m.title,
    season: m.season,
    episode: m.episode,
    ...(anilist && { anilist }),
    ...(mal && { mal }),
    ...(names.length && { names: names.slice(0, 4) }),
    ...(m.duration && { duration: Math.round(m.duration * 100) / 100 }),
    ...(total && { total }),
  }
}
export const sameEpisode = (a: Episode, b: Episode) =>
  a.title === b.title && a.season === b.season && a.episode === b.episode && a.anilist === b.anilist

/** Two copies of the same version differ in less than this, in seconds. */
const SAME = 2
const apart = (m: Media, e: Episode) =>
  m.duration && e.duration ? Math.abs(m.duration - e.duration) : 0
export const sameLength = (m: Media, e: Episode) => apart(m, e) <= SAME

/** The version that this person usually watches, unless another one lasts the same as the room's. */
function editionOf(row: Media, e: Episode, unavailable: Shelf['unavailable']): Copy {
  const files = (row.variants ?? [row]).filter((m) => !unavailable(m))
  const usual = files.find((m) => m.id === row.id) ?? files[0] ?? row
  if (sameLength(usual, e)) return { media: usual, same: true }
  const near = files
    .filter((m) => m.duration && sameLength(m, e))
    .sort((a, b) => apart(a, e) - apart(b, e))[0]
  return near ? { media: near, same: true } : { media: usual, same: false }
}

/** Entries on AniList and MyAnimeList are per season, so sharing one is enough. Undefined if unknown. */
function sameEntry(about: Anime | null | undefined, e: Episode) {
  const { anilist, mal } = seasonIds(about)
  if (anilist && e.anilist) return anilist === e.anilist
  if (mal && e.mal) return mal === e.mal
}
function seasonsOf(series: Series[], e: Episode) {
  return series.flatMap((s) => {
    const seasons = new Map<number, Media[]>()
    for (const m of s.items) {
      if (!m.season !== !e.season) continue
      const list = seasons.get(m.season)
      if (list) list.push(m)
      else seasons.set(m.season, [m])
    }
    return [...seasons.values()]
  })
}

/** This person's copy of the room's episode. Never a different episode, even if there is no other. */
export function findCopy(e: Episode, shelf: Shelf): Copy | undefined {
  const wanted = placesOf(e.title, e.names ?? [], e.season)
  let best: (Copy & { rank: number }) | undefined
  for (const items of seasonsOf(shelf.series, e)) {
    const row = items.find((m) => m.episode === e.episode)
    if (!row) continue
    const about = shelf.about(row)
    const entry = sameEntry(about, e)
    // Two series can have the same name, for example a remake.
    if (entry === false) continue
    if (!entry) {
      const places = placesOf(row.title, namesOf(row, about), row.season)
      if (![...places].some((place) => wanted.has(place))) continue
    }
    const copy = editionOf(row, e, shelf.unavailable)
    const rank = (shelf.unavailable(copy.media) ? 0 : 4) + (entry ? 2 : 0) + (copy.same ? 1 : 0)
    if (!best || rank > best.rank) best = { ...copy, rank }
  }
  return best && { media: best.media, same: best.same }
}

type DetailOf = (id: number) => Promise<Detail>
/** The entry and the ones that continue it, with the number of episodes that come before each one. */
async function* sequels(id: number, detail: DetailOf) {
  const seen = new Set<number>()
  for (let before = 0; !seen.has(id) && seen.size < 12;) {
    const card = await detail(id)
    if (card.id !== id || !card.episodes) return
    seen.add(id)
    yield { card, id, before, count: card.episodes }
    const next = related(card, 'SEQUEL')
    if (typeof next?.id !== 'number') return
    before += card.episodes
    id = next.id
  }
}
/**
 * Some releases go on counting from one season to the next, so their episode 30 is the 6th of the
 * second one. AniList says how many episodes each season has, and in which order they come.
 */
export async function findRenumbered(e: Episode, shelf: Shelf, detail: DetailOf) {
  if (!e.anilist || !e.season) return
  // The room goes on counting and this library doesn't. From a later season, it isn't clear since when.
  if (e.season === 1) {
    for await (const { card, id, before, count } of sequels(e.anilist, detail)) {
      if (e.episode > before + count) continue
      if (!before) break
      const { romaji, english, native } = card.title
      const names = [english, native].filter((name): name is string => !!name)
      const { duration } = e
      const mal = card.idMal ?? undefined
      const title = romaji || e.title
      const found = { title, names, season: 1, episode: e.episode - before, anilist: id, mal, duration }
      return findCopy(found, shelf)
    }
  }
  // This library goes on counting and the room doesn't.
  const base = (name: string) => key(split(name).base)
  const wanted = new Set([e.title, ...(e.names ?? [])].map(base))
  let left = 3
  for (const items of seasonsOf(shelf.series, e)) {
    const [first] = items
    const about = shelf.about(first)
    const { anilist } = seasonIds(about)
    if (first.season !== 1 || !anilist || anilist === e.anilist || !left) continue
    if (![first.title, ...namesOf(first, about)].some((name) => wanted.has(base(name ?? '')))) continue
    left--
    for await (const { id, before, count } of sequels(anilist, detail)) {
      if (id !== e.anilist) continue
      const row = e.episode <= count && items.find((m) => m.episode === before + e.episode)
      if (row) return editionOf(row, e, shelf.unavailable)
      break
    }
  }
}

// What the screen says

/** Where the room is, `elapsed` seconds after receiving this view. */
export function placeOf(view: View, elapsed: number) {
  const at = view.position + (view.phase === 'playing' ? elapsed * view.rate : 0)
  const end = view.episode?.duration
  return Math.max(0, end ? Math.min(at, end) : at)
}
type State = 'gone' | 'here' | 'prepared' | 'missing' | 'away' | 'loading' | 'different' | 'watching'
export function stateOf(p: Person, view: View): State {
  if (!p.here) return 'gone'
  if (!view.episode) return 'here'
  if (view.check && p.prepared) return 'prepared'
  if (p.player === 'away') return p.match === 'missing' ? 'missing' : 'away'
  if (p.player === 'loading' || view.waiting.includes(p.id)) return 'loading'
  return p.match === 'different' ? 'different' : 'watching'
}
export type Happening = Card & {
  what: 'came' | 'went' | 'host' | 'episode'
  episode?: Episode
}
export type Line = { key: number; at: number } & (
  { said: Said; happened?: undefined } | { happened: Happening; said?: undefined }
)
type Block = {
  key: number
  at: number
  /** The first of several messages in a row from the same person. */
  said?: Said
  texts: string[]
  happened?: Happening
  reacted?: { name: string; react: Reaction; times: number }[]
}
/** Messages in a row from the same person go together, and so do the reactions of everybody. */
export function blocks(log: Line[]) {
  const list: Block[] = []
  for (const { key, at, said, happened } of log) {
    const last = list.at(-1)
    if (happened) list.push({ key, at, texts: [], happened })
    else if (said.react) {
      const { name, react } = said
      const reacted = last?.reacted ?? []
      const same = reacted.find((r) => r.name === name && r.react === react)
      if (same) same.times++
      else reacted.push({ name, react, times: 1 })
      if (!last?.reacted) list.push({ key, at, texts: [], reacted })
    } else if (last?.said?.from === said.from && at - last.at < 5 * 60000)
      last.texts.push(said.text ?? '')
    else list.push({ key, at, texts: [said.text ?? ''], said })
  }
  return list
}
/** What the chat tells between messages. */
export function happenings(before: View | null, now: View): Happening[] {
  if (!before?.me || before.me !== now.me || !before.people.length) return []
  const card = (id: string | null | undefined): Card => {
    const { name = '', color = '' } = now.people.find((p) => p.id === id) ?? {}
    return { name, color }
  }
  const were = new Map(before.people.map((p) => [p.id, p]))
  const are = new Set(now.people.map((p) => p.id))
  const list: Happening[] = []
  for (const { id, name, color } of now.people)
    if (!were.has(id)) list.push({ what: 'came', name, color })
  for (const { id, name, color } of before.people)
    if (!are.has(id)) list.push({ what: 'went', name, color })
  if (now.host !== before.host) list.push({ what: 'host', ...card(now.host) })
  if (now.episode && now.episode.n !== before.episode?.n) {
    const by = now.last?.kind === 'media' ? now.last.by : null
    list.push({ what: 'episode', ...card(by), episode: now.episode })
  }
  return list
}
