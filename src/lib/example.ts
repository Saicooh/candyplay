import { seasonName } from './format.ts'
import { t } from './i18n.ts'
import { key } from './titles.ts'
import type { Info, Media, Snapshot, Track } from './types.ts'

const image = (id: string) => '/art/' + id + '.avif'
const show = (id: string, title: string, aliases: string[] = []) => ({
  id,
  title,
  aliases,
  poster: image(id),
  season: 1,
  banner: undefined as string | undefined,
  day: undefined as string | undefined,
  frames: new Map<number, string>(),
})
const stills = (id: string, episodes: number[]) =>
  new Map(episodes.map((n) => [n, image(id + '-ep0' + n)]))

export const demoArt = {
  banner: image('art3'),
  day: image('art4'),
  logo: image('frieren'),
  frame: image('ep35_2'),
  preview: image('ep35_8'),
}
const azumanga = {
  ...show('azumanga-cover', 'Azumanga Daioh'),
  banner: image('azumanga-banner'),
  day: image('azumanga-banner'),
  frames: stills('azumanga', [1, 2, 3, 6, 7, 8, 9]),
}
const frieren = {
  ...show('art3', 'Frieren', [
    'Sousou no Frieren',
    'Frieren Beyond Journey’s End',
    'Frieren más allá del final del viaje',
  ]),
  ...demoArt,
  season: 2,
  frames: new Map([
    [6, demoArt.preview],
    [7, demoArt.frame],
  ]),
}
function wide(id: string, title: string, aliases: string[] = []) {
  const banner = image(id + '-banner')
  return { ...show(id, title, aliases), banner, day: banner, frames: stills(id, [6, 7, 8]) }
}
const bebop = wide('bebop', 'Cowboy Bebop')
const eva = wide('evangelion', 'Neon Genesis Evangelion', ['Shin Seiki Evangelion'])
export const naruto = wide('naruto', 'Naruto')
const spy = wide('m2', 'SPY×FAMILY')
const bocchi = wide('m4', 'Bocchi the Rock!')
const haikyu = wide('haikyu', 'Haikyu!!', ['Haikyuu'])
const violet = wide('violet', 'Violet Evergarden')
const vinland = wide('vinland', 'Vinland Saga')
const keion = wide('k_on', 'K-ON!')
const hunter = wide('hxh', 'Hunter × Hunter', ['HxH'])
const alchemist = wide('fmab', 'Fullmetal Alchemist Brotherhood', ['Hagane no Renkinjutsushi', 'FMAB'])
const mushishi = wide('mushishi', 'Mushi-Shi')
const catalog = [
  frieren,
  show('m1', 'Jujutsu Kaisen'),
  spy,
  show('m8', 'Demon Slayer', ['Kimetsu no Yaiba', 'Demon Slayer Kimetsu no Yaiba']),
  bocchi,
  show('m3', 'DAN DA DAN'),
  show('m10', 'One Piece'),
  show('m6', 'Chainsaw Man'),
  show('m7', 'Los diarios de la boticaria', ['Kusuriya no Hitorigoto', 'The Apothecary Diaries']),
  show('m9', 'Attack on Titan', ['Shingeki no Kyojin']),
  show('m5', 'Solo Leveling', ['Ore dake Level Up na Ken']),
  show('m14', 'Death Note'),
  bebop,
  haikyu,
  violet,
  show('mob', 'Mob Psycho 100'),
  show('steins', 'Steins;Gate'),
  show('fruits', 'Fruits Basket'),
  vinland,
  keion,
  hunter,
  show('erased', 'ERASED', ['Boku dake ga Inai Machi']),
  show('toradora', 'Toradora!'),
  alchemist,
  azumanga,
  show('blue_lock', 'Blue Lock'),
  show('nana', 'NANA'),
  show('trigun', 'Trigun'),
  show('yuru', 'Laid-Back Camp', ['Yuru Camp']),
  eva,
  show('nichijou', 'Nichijou', ['My Ordinary Life']),
  show('opm', 'One Punch Man'),
  show('chihaya', 'Chihayafuru'),
  show('monster', 'Monster'),
  show('konosuba', 'KonoSuba'),
  show('sakamichi', 'Kids on the Slope', ['Sakamichi no Apollon']),
  show('drstone', 'Dr. STONE'),
  show('madoka', 'Puella Magi Madoka Magica', ['Mahou Shoujo Madoka Magica']),
  naruto,
  show('horimiya', 'Horimiya'),
  mushishi,
  show('gurren', 'Gurren Lagann', ['Tengen Toppa Gurren Lagann']),
  show('lain', 'Serial Experiments Lain'),
  show('bleach', 'Bleach'),
  show('clannad', 'Clannad'),
]
const byTitle = new Map(
  catalog.flatMap((show) => [show.title, ...show.aliases].map((name) => [key(name), show.id] as const)),
)
export function artKey(title: string) {
  return byTitle.get(key(title))
}

// Keep the same cast throughout a session, even when a preview remounts.
const today = new Date()
const day = Math.floor((today.getTime() - today.getTimezoneOffset() * 60000) / 86400000)
const featured = [
  frieren,
  bebop,
  bocchi,
  violet,
  hunter,
  azumanga,
  vinland,
  spy,
  mushishi,
  haikyu,
  eva,
  keion,
  alchemist,
  naruto,
]
export function showcase(offset: number, date = day) {
  return catalog[(date + offset) % catalog.length]
}
export function backdrop(offset: number, date = day) {
  return featured[(date + offset) % featured.length]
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
  6: { title: t('example.request') },
  8: {
    title: t('example.ending'),
    text: t('example.endingText'),
  },
}

export const demoInfo: Info = {
  tracks: demoTracks,
  duration: 1420,
  width: 1920,
  height: 1080,
  fps: 23.976,
}
export function example(date = day): Snapshot {
  const disk = t('example.disk')
  const server = t('example.server')
  const unsorted = t('example.file', { season: '02', episode: '09' })
  const now = Date.now()
  const items: Media[] = []
  const blank = { reviewed: 0, missing: false, unsure: false }
  const lead = backdrop(0, date)
  for (const [index, series] of catalog.entries()) {
    const { title, poster, aliases, banner, day, season, frames } = series
    // A different group of six is in progress each day.
    const i = (((index - date * 6) % catalog.length) + catalog.length) % catalog.length
    const active = series === lead
    const isFrieren = series === frieren
    const current = active ? 7 : [7, 4, 9, 3, 2, 5][i] || 1
    const fraction = active ? 0.348 : [0.348, 0.45, 0.386, 0.405, 0.62, 0.753][i] || 0
    const hoursAgo = active ? 0 : ([1, 2.7, 24.5, 47, 72, 74][i] ?? i * 24)
    const finished = !active && (i === 7 || i === 11)
    const remote = !active && (i === 4 || i === 5)
    for (let n = 1; n <= 10; n++) {
      const file = t('example.file', { season, episode: String(n).padStart(2, '0') })
      const watched = n < current || finished
      const last = finished ? 10 : current
      const position = watched ? 1420 : n === current ? Math.round(fraction * 1420) : 0
      const absent = isFrieren && n === 9
      items.push({
        ...blank,
        sample: {
          poster,
          aliases,
          banner,
          day,
          frame: frames.get(n),
          ...(isFrieren ? { logo: demoArt.logo, detail: demoDetails[n] } : {}),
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
        path: `${remote ? server : disk}\\${title}\\${seasonName(season)}\\${title} - ${file}.mkv`,
        played: position ? now - (hoursAgo + (last - n) * 23.15) * 3600000 : 0,
      })
    }
  }
  items.push({
    ...blank,
    id: -items.length - 1,
    title: unsorted,
    season: 2,
    episode: 9,
    folder: 1,
    duration: 1420,
    position: 0,
    watched: false,
    played: 0,
    unsure: true,
    path: `${disk}\\${t('example.unsorted')}\\${unsorted}.mkv`,
  })
  return {
    items,
    folders: [
      { id: 1, path: disk, online: true, deep: true },
      { id: 2, path: server, online: false, deep: true },
    ],
    choices: {},
    series: [],
    seasons: catalog.map((series) => ({ title: series.title, season: series.season, total: 10 })),
  }
}
