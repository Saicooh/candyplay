/**
 * Prepend each release, including patches. Keep older highlights for skipped updates.
 * Only what matters to the people using Candyplay. The changelog has the rest.
 */
export const releases = [
  { version: '1.1.0', highlights: ['roomQueue', 'collections', 'yearInAnime', 'deband'] },
  { version: '1.0.5', highlights: ['premieres', 'missingAhead', 'canon'] },
  { version: '1.0.4', highlights: ['autoSkip'] },
  { version: '1.0.3', highlights: ['photoCrop', 'discordLink'] },
  { version: '1.0.2', highlights: ['reactions', 'photos', 'discordThumbs'] },
  { version: '1.0.1', highlights: ['rooms', 'roomChat'] },
  { version: '1.0.0', highlights: ['party', 'episodes', 'merge', 'foldersAuto'] },
  { version: '0.9.0', highlights: ['mergeLists', 'stats', 'watched', 'identify'] },
  { version: '0.8.0', highlights: ['lists', 'roulette', 'sync', 'copies'] },
] as const
export const edition = releases[0].version
export type Release = (typeof releases)[number]
export type Highlight = Release['highlights'][number]

const { compare } = new Intl.Collator('en', { numeric: true })

/** Existing installations before 0.8.0 have preferences but no news marker. */
export function pendingNews(seen: string | null, firstVisit: boolean): readonly Release[] {
  if (firstVisit || seen === edition) return []
  if (seen === null) return releases
  if (!/^\d+\.\d+\.\d+$/.test(seen)) return [releases[0]]
  return releases.filter((release) => compare(release.version, seen) > 0)
}

/** The bilingual changelog also covers versions that predate the highlights dialog. */
export function releaseNotes(markdown: string, language: string) {
  const heading = language.startsWith('es') ? 'Español' : 'English'
  return markdown
    .split(/^## /m)
    .slice(1)
    .map((section) => {
      const version = section.split(/\s/, 1)[0]
      const translated = section.split(/^### /m).find((part) => part.startsWith(heading)) ?? ''
      const [intro, ...categories] = translated.split(/^#### /m)
      // Before 1.0.2 the first paragraph was the installer and the list had no headings.
      const summary = categories.length ? intro.slice(heading.length).trim() : ''
      const sections = (categories.length ? categories : [intro]).map((part) => ({
        title: categories.length ? part.split('\n', 1)[0].trim() : '',
        changes: [...part.matchAll(/^- (.+)$/gm)].map((match) => match[1]),
      }))
      return { version, summary, sections }
    })
}
