import { invoke } from '@tauri-apps/api/core'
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
  /** Sin historial ni actividad en Discord. */
  hidden?: boolean
  /** Solo ocultar la actividad hasta volver a la biblioteca. */
  hideDiscord?: boolean
}
type Start = Privacy & {
  /** Desde el principio, aunque quedara a medias. */
  restart?: boolean
  at?: number
}
/** Punto en el que se cortó la última reproducción. */
export const interrupted = $state({ at: 0, privacy: {} as Privacy })
/** Mantiene la biblioteca montada detrás del vídeo, incluso al encadenar episodios. */
export const playback = $state({ active: false })
/** Dónde se seguiría en una versión con otra duración, y cuánto más dura. */
export const elsewhere = $state({ at: 0, apart: 0, privacy: {} as Privacy })

const video = shortcuts.filter((s) => s.where === 'video')
/** La temporada y la cola, para la lista lateral del reproductor. */
function lists(m: Media) {
  const usable = (e: Media) => !library.unavailable(e)
  const all = (library.ownerOf(m)?.items ?? []).map((e) => sameEdition(e, m, usable))
  const next = nextEpisode(all, m, usable)
  return {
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
/** Lo que el reproductor necesita saber para un episodio. */
function options(m: Media, { restart, at, hidden, hideDiscord }: Start, carried: Partial<Outcome>) {
  const prefs = preferences.saved
  return {
    ...prefs,
    discord: prefs.discord && !hidden && !m.unsure,
    hideDiscord: !!hideDiscord,
    ...lists(m),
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
/** Muestra la serie que se está viendo cuando la ficha abierta era la de otro episodio. */
function follow(m: Media) {
  if (!router.selected) return
  router.selected = library.ownerOf(m)?.title ?? router.selected
  router.season = m.season
}
/** Reproduce un episodio y los que se pidan desde el reproductor. */
export async function play(media: Media, start: Start = {}) {
  dialogs.close()
  menu.close()
  if (notices.busy || playback.active) return
  if (media.id < 0) {
    dialogs.show('sample', { m: media })
    return
  }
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
      const opts = options(m, start, carried)
      if (opts.discord && !opts.hideDiscord && opts.metadata) {
        void artwork.refreshPoster(m).catch(() => {})
      }
      const result: Outcome = await invoke('play', { id: m.id, options: opts })
      await library.reload()
      // Durante el vídeo pudo añadirse un archivo de subtítulos.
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
    if (router.page === 'home' && !library.series.some((s) => s.status === 'watching')) {
      router.tab = 'all'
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
/** Abre lo primero de la cola. */
export function playQueue() {
  const [first] = queue.items
  if (!first) return
  queue.remove(first.id)
  play(first)
}
/** Lleva a la ficha del episodio que se interrumpió. */
export async function returnTo(m: Media) {
  dialogs.close()
  const s = library.ownerOf(m)
  if (s && !router.active) await router.open(s)
  router.season = m.season
  router.focusEpisode(m)
}
