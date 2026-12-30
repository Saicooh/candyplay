import { t } from './i18n.ts'
import type { Picked, Track } from './types.ts'

const iso: Record<string, string> = {
  ja: 'jpn',
  es: 'spa',
  en: 'eng',
  pt: 'por',
  fr: 'fra',
  fre: 'fra',
  de: 'deu',
  ger: 'deu',
  it: 'ita',
  ko: 'kor',
  zh: 'zho',
  chi: 'zho',
}
const languages: Record<string, string> = {
  jpn: t('languages.jpn'),
  spa: t('languages.spa'),
  eng: t('languages.eng'),
  por: t('languages.por'),
  fra: t('languages.fra'),
  deu: t('languages.deu'),
  ita: t('languages.ita'),
  kor: t('languages.kor'),
  zho: t('languages.zho'),
}

export const preferred = {
  auto: t('languages.auto'),
  jpn: languages.jpn,
  spa: languages.spa,
  eng: languages.eng,
  por: languages.por,
}
const signsWords = /sign|song|cartel|letrero|canci[oó]n|forzad|forced|karaoke/
// The language comes from the file and can also be the name of an Object property.
export const code = (lang: string) => {
  const l = lang.toLowerCase().split(/[-_]/)[0]
  return Object.hasOwn(iso, l) ? iso[l] : l
}
const language = (t: Track) => code(t.lang)
const full = /full|complet|dialog|diálogo/
const signs = (t: Track) =>
  t.forced || (!full.test(t.title.toLowerCase()) && signsWords.test(t.title.toLowerCase()))
const region = (t: Track) => {
  const suffix = t.lang.toLowerCase().split(/[-_]/)[1]
  if (language(t) === 'spa') {
    if (['419', 'la', 'mx'].includes(suffix) || /latin/i.test(t.title)) return '419'
    if (suffix === 'es' || /castellano|españa/i.test(t.title)) return 'es'
  }
  return suffix || undefined
}
/** Keep the preview in sync with track selection in tracks.lua. */
export function pick(
  tracks: Track[],
  kind: Track['type'],
  saved: Picked | undefined,
  preferred: string,
) {
  const list = tracks.filter((t) => t.type === kind)
  if (saved?.off || (!saved && preferred === 'no')) return
  const auto = list.find((t) => t.default) ?? (kind === 'audio' ? list[0] : undefined)
  if (!saved && preferred === 'auto') return auto
  let best: Track | undefined
  let score = 29
  for (const t of list) {
    const lang = language(t)
    if (lang !== preferred && lang !== saved?.lang) continue
    let n = lang === preferred ? 30 : 0
    if (t.default) n++
    if (/comment|comentario/i.test(t.title)) n -= 12
    // A matching subtitle role beats the region, then the title and track ID.
    if (kind === 'sub' && signs(t) === (saved?.signs ?? false)) n += 64
    if (saved && lang === saved.lang) {
      n += 120 + (saved.region && saved.region === region(t) ? 32 : 0)
      n += (saved.title === t.title ? 20 : 0) + (saved.id === t.id ? 2 : 0)
    }
    if (n > score) {
      best = t
      score = n
    }
  }
  return best ?? auto
}
export const chosen = (t: Track): Picked => ({
  lang: language(t),
  region: region(t),
  title: t.title,
  id: t.id,
  signs: signs(t),
})
export function trackLabel(track: Track) {
  const l = language(track)
  let title = track.title
  const latin = l === 'spa' && region(track) === '419'
  const base = latin
    ? t('languages.latin')
    : Object.hasOwn(languages, l)
      ? languages[l]
      : l.toUpperCase()
  if (track.type === 'sub' && signs(track))
    return base ? `${base} (${t('tracks.signs')})` : t('tracks.signs')
  if (track.type === 'sub' && full.test(title.toLowerCase()))
    return t('settings.subtitles.full', { language: base }).trim()
  if (/latin/i.test(title)) title = ''
  if (!base) return title || t('tracks.number', { n: track.id })
  return !title || title.toLowerCase() === base.toLowerCase() ? base : `${base} (${title})`
}
export function trackNote(track: Track) {
  const codec = track.codec.toUpperCase()
  if (track.type === 'sub') return track.external ? t('tracks.external') : codec
  const layout = { 1: t('tracks.mono'), 2: t('tracks.stereo'), 6: '5.1', 8: '7.1' }[track.channels]
  return [layout, codec].filter(Boolean).join(' ')
}
