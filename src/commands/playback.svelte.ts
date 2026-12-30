import { invoke } from '@tauri-apps/api/core'
import { afterExtras, isExtra, offsetOf } from '../lib/episodeTags'
import { guide, guideId, overrides } from '../state/episodeTags.svelte'
import { episodeName, place, reached } from '../lib/format'
import { t } from '../lib/i18n'
import { nextEpisode, sameEdition } from '../lib/series'
import { shortcuts } from '../lib/shortcuts'
import { tuning } from '../lib/tuning'
import type { Media } from '../lib/types'
import { artwork } from '../state/artwork.svelte'
import { dialogs, menu } from '../state/dialogs.svelte'
import { files } from '../state/files.svelte'
import { library } from '../state/library.svelte'
import { win } from '../state/native'
import { notices } from '../state/notices.svelte'
import { preferences } from '../state/preferences.svelte'
import { queue } from '../state/queue.svelte'
import { room } from '../state/room.svelte'
import { router } from '../state/router.svelte'
import { locate } from './episodes'
import { follows, leftPlayer, share } from './room.svelte'
import { otherVersion } from './sound'

type Outcome = {
  open: number | null
  queue: number[]
  stopped: number | null
  fullscreen: boolean
  volume: number
  speed: number
  fps: boolean
  hideDiscord: boolean
  /** The message to the room that was being written in the player. */
  draft: string | null
}
type Privacy = {
  /** Disable history updates and Discord activity for this session. */
  hidden?: boolean
  /** Hide Discord activity until the player returns to the library. */
  hideDiscord?: boolean
}
export type Start = Privacy & {
  restart?: boolean
  at?: number
  /** The room's episode, to watch it with the others. */
  room?: number
  /** Without the room, although there is one. */
  alone?: boolean
  /** The room's episode when this person chose, in case someone else's comes first. */
  after?: number
  /** Leave it ready in the room without opening the player, to invite the others first. */
  quiet?: boolean
}
/** What a question in the middle must not forget. */
type Same = Omit<Start, 'restart' | 'at' | 'room'>

export const interrupted = $state({ at: 0, same: {} as Same, room: false })
export const playback = $state<{
  active: boolean
  finished?: Media
  /** The room's episode that the player follows. */
  room?: number
}>({ active: false })
export const elsewhere = $state({ at: 0, apart: 0, same: {} as Same })

const video = shortcuts.filter((s) => s.where === 'video')

function lists(m: Media, hidden: boolean, signal: AbortSignal) {
  const usable = (e: Media) => !library.unavailable(e)
  const all = (library.ownerOf(m)?.items ?? []).map((e) => sameEdition(e, m, usable))
  const next = nextEpisode(all, m, usable)
  const prefs = preferences.saved
  const id = guideId(m)
  const manual = overrides(m)
  let autoTarget
  let guideToken: string | undefined
  let autoNext = prefs.autoNext
  if (
    prefs.autoNext &&
    prefs.skipExtras &&
    (id || manual) &&
    next &&
    !next.gap &&
    next.media.season === m.season
  ) {
    const tag = (n: number) => manual?.[n] ?? (id ? guide.cached(id, offsetOf(n))?.[n] : undefined)
    const target = () =>
      isExtra(tag(next.media.episode)) ? afterExtras(all, m, tag, usable) : next.media
    const initial = target()
    if (!initial) autoNext = false
    else if (initial.id !== next.media.id) autoTarget = { id: initial.id, label: place(initial) }

    // The first lookup can take several seconds. Start immediately with the saved
    // guide and let mpv use the new result only at the end of this video.
    if (!hidden && id) {
      const token = crypto.randomUUID()
      guideToken = token
      const refresh = async () => {
        let offset = offsetOf(next.media.episode)
        while (!signal.aborted) {
          await guide.load(id, offset)
          if (signal.aborted) return
          const updated = target()
          if (updated && offsetOf(updated.episode) > offset) {
            offset += 100
            continue
          }
          if (updated?.id !== initial?.id)
            await invoke('update_autoplay', { token, target: updated?.id ?? null })
          return
        }
      }
      void refresh().catch(() => {})
    }
  }
  return {
    autoNext,
    autoTarget,
    guideToken,
    next: next ? { id: next.media.id, label: place(next.media), gap: next.gap } : null,
    episodes: all
      .filter((e) => e.season === m.season)
      .map((e) => ({
        id: e.id,
        label: episodeName(e),
        now: e.episode === m.episode,
        missing: !usable(e),
        note: e.watched ? t('episode.watched') : e.position && e.duration ? reached(e) : null,
      })),
    queue: queue.items
      .filter((e) => e.id !== m.id)
      .map((e) => ({ id: e.id, title: e.title, label: place(e) })),
  }
}

function options(
  m: Media,
  { restart, at, hidden, hideDiscord, room }: Start,
  carried: Partial<Outcome>,
  signal: AbortSignal,
) {
  const prefs = preferences.saved
  return {
    ...prefs,
    discord: prefs.discord && !hidden && !m.unsure,
    hideDiscord: !!hideDiscord,
    ...lists(m, !!hidden, signal),
    room,
    tuning,
    reducedMotion: matchMedia('(prefers-reduced-motion: reduce)').matches,
    skin: prefs.skinAuto ? (preferences.light ? 'sakura' : 'midnight') : prefs.skin,
    resume: prefs.resume && !restart,
    start: at,
    private: !!hidden,
    fullscreen: carried.fullscreen ?? prefs.fullscreen,
    volume: carried.volume ?? prefs.volume,
    speed: carried.speed ?? prefs.speed,
    fps: carried.fps ?? prefs.fps,
    draft: (room !== undefined && carried.draft) || undefined,
    keys: Object.fromEntries(video.map((s) => [s.id, prefs.keys[s.id]])),
    help: video.map((s) => [
      s.id,
      s.id === 'back' || s.id === 'forward'
        ? t(`settings.shortcuts.${s.id}`, { n: prefs.seek })
        : s.name,
    ]),
  }
}

function follow(m: Media) {
  if (!router.selected) return
  router.selected = library.ownerOf(m)?.title ?? router.selected
  router.season = m.season
}

export async function play(media: Media, start: Start = {}) {
  dialogs.close()
  menu.close()
  if (notices.busy || playback.active) return
  const shared = room.on && start.room === undefined && !start.alone
  if (shared && (media.id > 0 || room.simulated) && share(media, start)) return
  if (media.id < 0) {
    dialogs.show('sample', { m: media })
    return
  }
  playback.finished = undefined
  let m: Media | undefined = media
  let carried: Partial<Outcome> = {}
  let last = media
  let originalFullscreen = false
  try {
    while (m) {
      if (library.unavailable(m)) {
        locate(m)
        if (start.room !== undefined) leftPlayer()
        break
      }
      if (start.room !== undefined && start.room !== room.n) break
      last = m
      notices.busy = t('notices.opening', { title: m.title })
      if (start.room !== undefined) start = { ...start, at: room.position }
      else if (preferences.saved.resume && !start.restart && start.at === undefined) {
        const point = await otherVersion(m)
        if (point && !point.sure) {
          const { hidden, hideDiscord, alone } = start
          Object.assign(elsewhere, point, { same: { hidden, hideDiscord, alone } })
          dialogs.show('otherVersion', { m })
          break
        }
        if (point) start = { ...start, at: point.at }
      }
      if (!playback.active) {
        originalFullscreen = (await win?.isFullscreen()) ?? false
        playback.active = true
      }
      playback.room = start.room
      if (start.room === undefined) {
        room.taking = false
        room.due = 0
      }
      const session = new AbortController()
      const opts = options(m, start, carried, session.signal)
      if (opts.discord && !opts.hideDiscord && opts.metadata) {
        void artwork.refreshPoster(m).catch(() => {})
      }
      const result = await invoke<Outcome>('play', { id: m.id, options: opts }).finally(() =>
        session.abort(),
      )
      await library.reload()
      if (
        !start.hidden &&
        !m.watched &&
        m.season &&
        !library.isHidden(m.title) &&
        library.find(m.id)?.watched
      ) {
        const total = library.totalOf(m.title, m.season) || artwork.of(m)?.episodes
        if (total === m.episode) playback.finished = m
      }
      // Playback may have added external subtitles.
      files.forget(m.id)
      queue.ids = result.queue
      const together = start.room !== undefined
      start = { hidden: start.hidden, hideDiscord: result.hideDiscord, alone: start.alone }
      carried = result
      if (result.stopped !== null) {
        Object.assign(interrupted, { at: result.stopped, same: start, room: together })
        dialogs.show('interrupted', { m })
      }
      m = result.open === null ? undefined : library.find(result.open)
      if (together) {
        const next = follows(result.open, m)
        m = next?.media
        start.room = next?.n
        // Without another player to go on in, the message goes to the chat of the page.
        if (!m && room.on && result.draft) room.rejected = result.draft
      }
      if (m) follow(m)
    }
  } catch (e) {
    notices.fail(e)
    if (start.room !== undefined) leftPlayer()
    await library.reload().catch(() => {})
  } finally {
    if (playback.active) {
      await win?.setFullscreen(originalFullscreen).catch(notices.fail)
      playback.active = false
      playback.room = undefined
    }
    notices.busy = ''
    if (!dialogs.element.open) router.focusEpisode(last)
  }
}
export const playOrLocate = (m: Media) => (library.unavailable(m) ? locate(m) : play(m))

export function playQueue() {
  const [first] = queue.items
  if (!first) return
  // The room can still choose something else.
  if (!room.on) queue.remove(first.id)
  play(first)
}

export async function returnTo(m: Media) {
  dialogs.close()
  const s = library.ownerOf(m)
  if (s && !router.active) await router.open(s)
  router.season = m.season
  router.focusEpisode(m)
}
