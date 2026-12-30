import { invoke } from '@tauri-apps/api/core'
import { episodeTitle } from '../lib/format'
import { t } from '../lib/i18n'
import type { Placed } from '../lib/placing'
import { key } from '../lib/titles'
import type { Choice, Info, Media } from '../lib/types'
import { dialogs, menu } from '../state/dialogs.svelte'
import { artwork } from '../state/artwork.svelte'
import { remapLabels } from '../state/episodeTags.svelte'
import { files } from '../state/files.svelte'
import { library } from '../state/library.svelte'
import { native } from '../state/native'
import { notices } from '../state/notices.svelte'
import { router } from '../state/router.svelte'
import { trackers, type Provider } from '../state/tracking.svelte'

export const needsApp = () => {
  if (!native) notices.show(t('notices.needsApp'))
  return !native
}
type Change =
  | { action: 'watched' | 'reset' | 'unlist' | 'remove' }
  | { action: 'edit'; title: string; season: number; episode: number; following: boolean }
  | { action: 'link'; target: number }
  | { action: 'rename'; title: string }
  | { action: 'pause'; on: boolean }
  | { action: 'total'; season: number; total: number }

export async function apply(id: number, command: string, args: Record<string, unknown> = {}) {
  dialogs.close()
  menu.close()
  if (id < 0) {
    notices.show(t('notices.exampleSeries'))
    return false
  }
  const done = !!(await library.run(t('notices.saving'), command, { id, ...args }))
  const { active } = router
  if (done && !active) router.selected = ''
  else if (active && !active.items.some((i) => i.season === router.season)) {
    router.season = active.current.season
  }
  return done
}
export const change = (id: number, change: Change) => apply(id, 'change', { change })

export async function watchThrough(m: Media, providers: Provider[]) {
  if (!(await apply(m.id, 'watched_through', { providers }))) return
  for (const provider of providers) trackers[provider].sync()
}

function follow(title: string, season = router.season) {
  router.selected = library.titles.exact(key(title))?.title ?? ''
  router.season = season
}

export async function correct(
  m: Media,
  title: string,
  season: number,
  episode: number,
  following = false,
) {
  const open = !!router.selected
  const before = library.own.items
  if (!(await change(m.id, { action: 'edit', title, season, episode, following }))) return
  remapLabels(before, library.own.items)
  router.identifying = undefined
  if (open) follow(title, season)
  const now = episodeTitle({ title, season, episode })
  notices.show(following ? t('notices.following', { episode: now }) : now)
}
export function identify(m: Media, as?: Media) {
  dialogs.close()
  menu.close()
  router.identifying = { m, as }
  router.body.scrollTop = 0
  inspect(m)
}

export async function link(title: string, season: number, episode: number) {
  const { m, as } = router.identifying!
  // Relink the existing entry to preserve its playback history.
  const lost = library.titles
    .exact(key(title))
    ?.items.find(
      (e) =>
        e.id !== m.id &&
        e.season === season &&
        e.episode === episode &&
        (e.id === as?.id || (e.missing && (season > 0 || e.kind === m.kind))),
    )
  if (!lost) return correct(m, title, season, episode)
  if (await change(m.id, { action: 'link', target: lost.id })) {
    files.forget(lost.id)
    router.identifying = undefined
    notices.show(episodeTitle({ title, season, episode }))
  }
}

export function identifyMany(many: Media[]) {
  router.identifying = { m: many[0], many }
  router.body.scrollTop = 0
}
export async function linkMany(title: string, placed: Placed[]) {
  if (placed[0].id < 0) return notices.show(t('notices.exampleSeries'))
  // These entries get a new file, so the details read from the old one no longer apply.
  const lost = (library.titles.exact(key(title))?.items ?? []).filter(
    (e) =>
      e.missing &&
      placed.some(
        (f) =>
          f.season === e.season &&
          f.episode === e.episode &&
          (f.season > 0 || library.find(f.id)?.kind === e.kind),
      ),
  )
  if (!(await library.run(t('notices.saving'), 'identify_files', { title, files: placed }))) return
  for (const e of lost) files.forget(e.id)
  router.identifying = undefined
  notices.show(t('identify.many.done', { n: placed.length, title }))
}

export async function relink(m: Media) {
  if (await apply(m.id, 'locate')) files.forget(m.id)
}
export async function rename(m: Media, title: string) {
  const { selected, season } = router
  const before = library.own.items
  if (await change(m.id, { action: 'rename', title })) {
    remapLabels(before, library.own.items)
    if (library.isHidden(m.title)) library.setHidden(title, true, m.title)
    artwork.rename(m.title, title)
    if (selected) follow(title, season)
  }
}

export async function inspect(m: Media) {
  if (!native || files.asked(m) || library.unavailable(m) || files.reading === m.id) return
  files.reading = m.id
  try {
    const found = await invoke<{ info: Info | null; duration: number }>('inspect', { id: m.id })
    files.store(m.id, found.info)
    if (found.duration !== m.duration) library.patch(m.id, { duration: found.duration })
  } catch {
    files.store(m.id, null)
  } finally {
    if (files.reading === m.id) files.reading = 0
  }
}
export function changeTracks(m: Media) {
  dialogs.show('tracks', { m })
  inspect(m)
}
export async function applyTracks(m: Media, choice: Choice, series: boolean) {
  dialogs.close()
  if (m.id > 0) await library.run(t('notices.saving'), 'set_tracks', { id: m.id, choice, series })
  else {
    if (series) {
      library.demo = { ...library.demo, choices: { ...library.demo.choices, [m.title]: choice } }
    }
    library.patch(m.id, { choice: series ? null : choice })
  }
}
export async function addSubtitle(m: Media) {
  if (m.id < 0) return notices.show(t('notices.exampleSubtitles'))
  if (needsApp() || !(await library.run(t('notices.readingSubtitles'), 'subtitle', { id: m.id }))) return
  files.forget(m.id)
  await inspect(m)
}
export function locate(m: Media) {
  dialogs.show(library.offline(m) ? 'offline' : 'locate', { m })
}
export async function reveal(id: number, folder = false) {
  menu.close()
  if (id < 0 || library.sample) return notices.show(t('notices.exampleFolders'))
  await invoke('reveal', { id, folder }).catch(notices.fail)
}
export function details(m: Media) {
  if (!router.revealed.includes(m.id)) router.revealed.push(m.id)
  dialogs.show('details', { m })
  inspect(m)
}

export const setCover = (m: Media, clear = false) => apply(m.id, 'set_cover', { clear })
