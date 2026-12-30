import { invoke } from '@tauri-apps/api/core'
import { afterExtras, offsetOf } from '../lib/episodeTags'
import { guide, guideId } from '../state/episodeTags'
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
import { router } from '../state/router.svelte'
import { locate } from './episodes'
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
}
type Privacy = {
  /** Disable history updates and Discord activity for this session. */
  hidden?: boolean
  /** Hide Discord activity until the player returns to the library. */
  hideDiscord?: boolean
}
type Start = Privacy & {
  restart?: boolean
  at?: number
}

export const interrupted = $state({ at: 0, privacy: {} as Privacy })
export const playback = $state<{ active: boolean; finished?: Media }>({ active: false })
export const elsewhere = $state({ at: 0, apart: 0, privacy: {} as Privacy })

const video = shortcuts.filter((s) => s.where === 'video')

async function lists(m: Media, hidden: boolean) {
  const usable = (e: Media) => !library.unavailable(e)
  const all = (library.ownerOf(m)?.items ?? []).map((e) => sameEdition(e, m, usable))
  const next = nextEpisode(all, m, usable)
  const prefs = preferences.saved
  const id = prefs.autoNext && prefs.skipExtras && guideId(m)
  let autoTarget
  let autoNext = prefs.autoNext
  if (id && next && !next.gap && next.media.season === m.season) {
    const offset = offsetOf(next.media.episode)
    // Starting a video must not wait for a slow provider. Private playback uses cached data only.
    if (!hidden) {
      const request = guide.load(id, offset).catch(() => {})
      if (!guide.cached(id, offset)) {
        await Promise.race([request, new Promise((resolve) => setTimeout(resolve, 1200))])
      }
    }
    const tag = (n: number) => guide.cached(id, offsetOf(n))?.[n]
    if (tag(next.media.episode)) {
      const target = afterExtras(all, m, tag, usable)
      if (!target) autoNext = false
      else if (target.id !== next.media.id) autoTarget = { id: target.id, label: place(target) }
    }
  }
  return {
    autoNext,
    autoTarget,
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

async function options(
  m: Media,
  { restart, at, hidden, hideDiscord }: Start,
  carried: Partial<Outcome>,
) {
  const prefs = preferences.saved
  return {
    ...prefs,
    discord: prefs.discord && !hidden && !m.unsure,
    hideDiscord: !!hideDiscord,
    ...(await lists(m, !!hidden)),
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
        break
      }
      last = m
      notices.busy = t('notices.opening', { title: m.title })
      if (preferences.saved.resume && !start.restart && start.at === undefined) {
        const point = await otherVersion(m)
        if (point && !point.sure) {
          Object.assign(elsewhere, point, {
            privacy: { hidden: start.hidden, hideDiscord: start.hideDiscord },
          })
          dialogs.show('otherVersion', { m })
          break
        }
        if (point) start = { ...start, at: point.at }
      }
      if (!playback.active) {
        originalFullscreen = (await win?.isFullscreen()) ?? false
        playback.active = true
      }
      const opts = await options(m, start, carried)
      if (opts.discord && !opts.hideDiscord && opts.metadata) {
        void artwork.refreshPoster(m).catch(() => {})
      }
      const result: Outcome = await invoke('play', { id: m.id, options: opts })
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
      start = { hidden: start.hidden, hideDiscord: result.hideDiscord }
      carried = result
      if (result.stopped !== null) {
        interrupted.at = result.stopped
        interrupted.privacy = start
        dialogs.show('interrupted', { m })
      }
      m = result.open === null ? undefined : library.find(result.open)
      if (m) follow(m)
    }
  } catch (e) {
    notices.fail(e)
    await library.reload().catch(() => {})
  } finally {
    if (playback.active) {
      await win?.setFullscreen(originalFullscreen).catch(notices.fail)
      playback.active = false
    }
    notices.busy = ''
    if (!dialogs.element.open) router.focusEpisode(last)
  }
}
export const playOrLocate = (m: Media) => (library.unavailable(m) ? locate(m) : play(m))

export function playQueue() {
  const [first] = queue.items
  if (!first) return
  queue.remove(first.id)
  play(first)
}

export async function returnTo(m: Media) {
  dialogs.close()
  const s = library.ownerOf(m)
  if (s && !router.active) await router.open(s)
  router.season = m.season
  router.focusEpisode(m)
}
