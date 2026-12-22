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
export const languages: Record<string, string> = {
  jpn: 'Japonés',
  spa: 'Español',
  eng: 'Inglés',
  por: 'Portugués',
  fra: 'Francés',
  deu: 'Alemán',
  ita: 'Italiano',
  kor: 'Coreano',
  zho: 'Chino',
}
/** Idiomas que se ofrecen como preferidos en Ajustes. */
export const preferred = {
  auto: 'Automático',
  jpn: 'Japonés',
  spa: 'Español',
  eng: 'Inglés',
  por: 'Portugués',
}
const signsWords = /sign|song|cartel|letrero|canci[oó]n|forzad|forced|karaoke/
const language = (t: Track) => {
  const l = t.lang.toLowerCase().split(/[-_]/)[0]
  return iso[l] ?? l
}
const signs = (t: Track) => t.forced || signsWords.test(t.title.toLowerCase())
/** Mismo criterio que select en tracks.lua. Sirve para anticipar las pistas en la ficha. */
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
    let n = language(t) === preferred ? 30 : 0
    if (t.default) n++
    if (/comment|comentario/i.test(t.title)) n -= 12
    if (kind === 'sub' && signs(t) === (saved?.signs ?? false)) n += 8
    if (saved && language(t) === saved.lang) {
      n += 60 + (saved.title === t.title ? 20 : 0) + (saved.id === t.id ? 2 : 0)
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
  title: t.title,
  id: t.id,
  signs: signs(t),
})
export function trackLabel(t: Track) {
  const l = language(t)
  let title = t.title
  const latin = l === 'spa' && (/419|la|mx/i.test(t.lang) || /latin/i.test(title))
  const base = latin ? 'Español latino' : (languages[l] ?? l.toUpperCase())
  if (t.type === 'sub' && signs(t))
    return base ? base + ' · Solo carteles y canciones' : 'Solo carteles y canciones'
  if (/latin/i.test(title)) title = ''
  if (t.type === 'sub' && /full|complet|dialog|diálogo/i.test(title)) return (base + ' completo').trim()
  if (!base) return title || 'Pista ' + t.id
  return !title || title.toLowerCase() === base.toLowerCase() ? base : base + ' · ' + title
}
export function trackNote(t: Track) {
  if (t.type === 'sub') return t.external ? 'Archivo externo' : t.codec.toUpperCase()
  const layout = { 1: 'Mono', 2: 'Estéreo', 6: '5.1', 8: '7.1' }[t.channels]
  return [layout, t.codec.toUpperCase()].filter(Boolean).join(' · ')
}
