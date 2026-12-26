import { key } from './titles.ts'
import type { Info, Media, Snapshot, Track } from './types.ts'

/** Recursos de la biblioteca ficticia, aislados de las series del usuario. */
export const names = [
  'Frieren',
  'Jujutsu Kaisen',
  'SPY×FAMILY',
  'Demon Slayer',
  'Bocchi the Rock!',
  'DAN DA DAN',
  'One Piece',
  'Chainsaw Man',
  'Los diarios de la boticaria',
  'Attack on Titan',
  'Solo Leveling',
  'Death Note',
]
const art = ['art3', 'm1', 'm2', 'm8', 'm4', 'm3', 'm10', 'm6', 'm7', 'm9', 'm5', 'm14']
const aliases = [
  ['sousounofrieren', 'frierenbeyondjourneysend', 'frierenmasalladelfinaldelviaje'],
  [],
  ['spyxfamily'],
  ['kimetsunoyaiba', 'demonslayerkimetsunoyaiba'],
  [],
  [],
  [],
  [],
  ['kusuriyanohitorigoto', 'theapothecarydiaries'],
  ['shingekinokyojin'],
  ['oredakelevelupnaken'],
  [],
]
const known = (slug: string) => names.findIndex((n, i) => key(n) === slug || aliases[i].includes(slug))
export function artKey(title: string) {
  return art[known(key(title))]
}

export const demoArt = {
  banner: '/art/art3.avif',
  day: '/art/art4.avif',
  logo: '/art/frieren.avif',
  frame: '/art/ep35_2.avif',
  preview: '/art/ep35_8.avif',
}
const demoTracks: Track[] = (
  [
    ['audio', 1, 'ja', '', 'aac'],
    ['audio', 2, 'es-419', '', 'aac'],
    ['sub', 1, 'es', 'Completos', 'ass'],
    ['sub', 2, 'es', 'Carteles y canciones', 'ass'],
  ] as const
).map(([type, id, lang, title, codec]) => ({
  type,
  id,
  lang,
  title,
  codec,
  default: id === 1,
  forced: false,
  external: false,
  channels: type === 'audio' ? 2 : 0,
}))
export const demoDetails: Record<number, { title: string; text?: string }> = {
  6: { title: 'La petición' },
  8: {
    title: 'Un final digno',
    text: 'Stark y Genau hacen frente a Revolte en la aldea. En el bosque, Frieren y sus compañeras se encuentran con otros dos demonios.',
  },
}
/** Pistas de cualquier vídeo del ejemplo. */
export const demoInfo: Info = {
  tracks: demoTracks,
  duration: 1420,
  width: 1920,
  height: 1080,
  fps: 23.976,
}
export function example(): Snapshot {
  const now = Date.now()
  const items: Media[] = []
  const blank = { reviewed: 0, missing: false, unsure: false }
  for (const [i, title] of names.entries()) {
    const current = [7, 4, 9, 3, 2, 5][i] || 1
    const season = i ? 1 : 2
    const remote = i === 4 || i === 5
    for (let n = 1; n <= 10; n++) {
      const watched = n < current || [7, 11].includes(i)
      const last = [7, 11].includes(i) ? 10 : current
      const position = watched
        ? 1420
        : n === current
          ? Math.round(([0.348, 0.45, 0.386, 0.405, 0.62, 0.753][i] || 0) * 1420)
          : 0
      const absent = !i && n === 9
      items.push({
        ...blank,
        sample: {
          poster: '/art/' + artKey(title) + '.avif',
          aliases: aliases[i],
          ...(i === 0
            ? {
                ...demoArt,
                frame: ({ 6: demoArt.preview, 7: demoArt.frame } as Record<number, string>)[n],
                detail: demoDetails[n],
              }
            : {}),
        },
        id: -items.length - 1,
        title,
        season,
        episode: n,
        folder: remote ? 2 : 1,
        duration: absent ? 0 : 1420,
        position,
        watched,
        missing: absent,
        path: `${remote ? '\\\\Servidor\\Series' : 'D:\\Vídeos\\Anime'}\\${title}\\Temporada ${season}\\${title} - T${season}E${String(n).padStart(2, '0')}.mkv`,
        played: position
          ? now - (([0, 2.7, 24.5, 47, 72, 74][i] ?? i * 24) + (last - n) * 23.15) * 3600000
          : 0,
      })
    }
  }
  items.push({
    ...blank,
    id: -items.length - 1,
    title: 'T02E09',
    season: 2,
    episode: 9,
    folder: 1,
    duration: 1420,
    position: 0,
    watched: false,
    played: 0,
    unsure: true,
    path: 'D:\\Vídeos\\Anime\\Sin clasificar\\T02E09.mkv',
  })
  return {
    items,
    folders: [
      { id: 1, path: 'D:\\Vídeos\\Anime', online: true, deep: true },
      { id: 2, path: '\\\\Servidor\\Series', online: false, deep: true },
    ],
    choices: {},
    series: [],
    seasons: names.map((title, i) => ({ title, season: i ? 1 : 2, total: 10 })),
  }
}
