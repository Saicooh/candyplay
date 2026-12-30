import { locale, t } from './i18n.ts'
import type { Screen } from './picture.ts'
import { defaults, type Settings } from './settings.ts'

type Counts = Record<
  'episodes' | 'series' | 'unsure' | 'missing' | 'folders' | 'remote' | 'offline',
  number
>
export type Report = {
  system: string
  webview: string
  cards: string
  mpv: boolean
  size: number
  library: Counts | null
  copies: number[]
  lists: string[]
  /** Newest first. */
  errors: { at: number; times: number; version: string; text: string }[]
}

/** Settings that differ from the defaults, one per line. */
export function changed(now: unknown, before: unknown, at = ''): string[] {
  if (JSON.stringify(now) === JSON.stringify(before)) return []
  const group = (v: unknown) => !!v && typeof v === 'object' && !Array.isArray(v)
  if (!group(now) || !group(before)) return [`${at}: ${JSON.stringify(now)}`]
  return Object.entries(now as object).flatMap(([key, value]) =>
    changed(value, (before as Record<string, unknown>)[key], at ? `${at}.${key}` : key),
  )
}

export function reportText(
  report: Report,
  about: { version: string; settings: Settings; screen?: Screen; now?: number },
) {
  const format = new Intl.DateTimeFormat(locale, { dateStyle: 'short', timeStyle: 'short' })
  const when = (time: number) => format.format(time)
  const { library, copies, errors } = report
  const { screen } = about
  // The report has no names.
  const { roomName, roomServer, roomPhoto, ...settings } = about.settings
  const fact = (label: string, value: string | number) => `${label}: ${value}`
  const size = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(report.size / 1e6)
  const none = t('report.none')
  const sections: [string, string[]][] = [
    [
      t('report.computer'),
      [
        report.system,
        `WebView2 ${report.webview}`,
        fact(t('report.cards'), report.cards || none),
        ...(screen
          ? [fact(t('report.screen'), `${screen.width} × ${screen.height}, ${screen.hz} Hz`)]
          : []),
        ...(report.mpv ? [] : [t('report.noPlayer')]),
        fact(t('report.language'), locale),
      ],
    ],
    [
      t('report.library'),
      [
        ...(library
          ? (['series', 'episodes', 'unsure', 'missing', 'folders', 'remote', 'offline'] as const).map(
              (key) => fact(t(`report.${key}`), library[key]),
            )
          : [t('report.closed')]),
        fact(t('report.size'), `${size} MB`),
        fact(
          t('report.copies'),
          copies.length ? `${copies.length} (${when(copies[0])})` : copies.length,
        ),
        fact(t('report.lists'), report.lists.join(', ') || none),
      ],
    ],
    [t('report.settings'), changed(settings, defaults)],
    [
      t('report.errors'),
      errors.map((e) => {
        const times = e.times > 1 ? `, ${t('report.times', { n: e.times })}` : ''
        return `${when(e.at)}, ${e.version}${times}\n${e.text}`
      }),
    ],
  ]
  const indent = (text: string) => text.replace(/^/gm, '  ')
  return [
    `Candyplay ${about.version}\n${when(about.now ?? Date.now())}`,
    ...sections.map(([title, lines]) =>
      [title, ...(lines.length ? lines : [none]).map(indent)].join('\n'),
    ),
  ]
    .join('\n\n')
    .concat('\n')
}
