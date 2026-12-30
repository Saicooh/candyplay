/** Prepend each release, including patches. Keep older highlights for skipped updates. */
export const releases = [
  {
    version: '1.0.0',
    highlights: [
      'party',
      'foldersAuto',
      'libraryReview',
      'marathons',
      'continuations',
      'playerTools',
      'episodes',
      'alerts',
      'merge',
      'syncHistory',
      'parts',
      'updates',
    ],
  },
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
      const translated = section.split(/^### /m).find((part) => part.startsWith(heading))
      const changes = [...(translated ?? '').matchAll(/^- (.+)$/gm)].map((match) => match[1])
      return { version, changes }
    })
}
