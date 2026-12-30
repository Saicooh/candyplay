import type { Media } from './types'

export const skipKinds = ['intro', 'ending'] as const
export type SkipKind = (typeof skipKinds)[number]
type SeriesSkips = Record<SkipKind, 'default' | 'auto' | 'manual'>
type Owner = Pick<Media, 'seriesId'>

const key = (m: Owner) => `seriesSkips:${m.seriesId}`

export function readSeriesSkips(m: Owner): SeriesSkips {
  const modes: SeriesSkips = { intro: 'default', ending: 'default' }
  if (m.seriesId == null) return modes
  try {
    const saved = JSON.parse(localStorage.getItem(key(m)) ?? '{}')
    for (const kind of skipKinds) {
      const mode = saved?.[kind]
      if (mode === 'auto' || mode === 'manual') modes[kind] = mode
    }
  } catch {
    // Unavailable or damaged preferences must never prevent playback.
  }
  return modes
}

export function saveSeriesSkips(m: Owner, modes: SeriesSkips) {
  if (m.seriesId == null) return
  if (skipKinds.every((kind) => modes[kind] === 'default')) localStorage.removeItem(key(m))
  else localStorage.setItem(key(m), JSON.stringify(modes))
}

export function playbackSkips(m: Owner, prefs: { autoSkipIntro: boolean; autoSkipEnding: boolean }) {
  const { intro, ending } = readSeriesSkips(m)
  return {
    autoSkipIntro: intro === 'default' ? prefs.autoSkipIntro : intro === 'auto',
    autoSkipEnding: ending === 'default' ? prefs.autoSkipEnding : ending === 'auto',
  }
}
