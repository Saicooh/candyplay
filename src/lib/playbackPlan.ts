import { afterExtras, isExtra, type Tag } from './episodeTags.ts'
import { episodeName, place, reached } from './format.ts'
import { t } from './i18n.ts'
import { nextEpisode, sameEdition, sameEpisode, type TotalOf } from './series.ts'
import type { Media } from './types.ts'

type Inputs = {
  current: Media
  series: Media[]
  queue: Media[]
  usable: (file: Media) => boolean
  autoNext: boolean
  skipExtras: boolean
  totalOf?: TotalOf
  tag?: (episode: number) => Tag | undefined
}

/** Decide navigation in one place. A late guide may change autoplay, never
 * the explicit next button, previous episode, or a queue edited inside mpv. */
export function playbackPlan({
  current,
  series,
  queue,
  usable,
  autoNext,
  skipExtras,
  tag,
  totalOf,
}: Inputs) {
  const all = series.map((e) => sameEdition(e, current, usable))
  const season = all.filter((e) => e.season === current.season)
  const index = season.findIndex((e) => sameEpisode(e, current))
  const previous = index > 0 ? season.slice(0, index).reverse().find(usable)?.id : undefined
  const next = nextEpisode(all, current, usable, totalOf)
  const guided =
    autoNext &&
    skipExtras &&
    tag &&
    current.season > 0 &&
    next &&
    !next.gap &&
    next.media.season === current.season
      ? next.media
      : undefined

  const resolve = () =>
    guided && tag && isExtra(tag(guided.episode)) ? afterExtras(all, current, tag, usable) : guided
  const initial = resolve()
  const target = (m: Media) => ({ id: m.id, label: place(m) })
  return {
    guide: guided ? { first: guided.episode, initial: initial?.id, resolve } : undefined,
    options: {
      previous,
      autoNext: guided ? !!initial : autoNext,
      autoTarget: initial && initial.id !== guided?.id ? target(initial) : undefined,
      next: next ? { ...target(next.media), gap: next.gap } : null,
      episodes: season.map((e, i) => ({
        id: e.id,
        label: episodeName(e),
        now: i === index,
        missing: !usable(e),
        note: e.watched ? t('episode.watched') : e.position && e.duration ? reached(e) : null,
      })),
      queue: queue.filter((e) => e.id !== current.id).map((e) => ({ ...target(e), title: e.title })),
    },
  }
}
