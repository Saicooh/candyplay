import { test } from 'node:test'
import assert from 'node:assert/strict'
import './texts.mjs'
import {
  availableEntries,
  cleanName,
  codeOf,
  crossings,
  describe,
  findCopy,
  findRenumbered,
  groups,
  linkOf,
  placeOf,
  readInvite,
  sameEpisode,
  serverName,
  shapeCode,
  stateOf,
} from '../src/lib/rooms.ts'
import { place as put, usual } from '../src/lib/reactions.ts'
import { group } from '../src/lib/series.ts'
import { clone, defaults, readSettings, serializeSettings } from '../src/lib/settings.ts'

let ids = 0
const file = (title, episode, extra) => ({
  id: ++ids,
  title,
  episode,
  season: 1,
  folder: 1,
  path: `D:/Vídeos/${title} - ${episode}.mkv`,
  watched: false,
  missing: false,
  unsure: false,
  played: 0,
  reviewed: 0,
  duration: 1420,
  position: 0,
  ...extra,
})
const season = (title, count, extra) =>
  Array.from({ length: count }, (_, i) => file(title, i + 1, extra))
/** `about` has the AniList entry of each title, as `Title` or `Title/season`. */
function shelf(items, about = {}, total = () => 0) {
  return {
    series: group(items),
    total,
    unavailable: (m) => m.missing,
    about(m) {
      const known = about[m.title + '/' + m.season] ?? about[m.title]
      if (!known) return
      const { id, mal, title = m.title, aliases = [], native = '', episodes = null } = known
      return {
        selection: { source: 'anilist', id },
        linkedId: id,
        malId: mal,
        title,
        aliases,
        native,
        episodes,
      }
    },
  }
}
const found = (episode, on) => {
  const copy = findCopy(episode, on)
  return copy && [copy.media.title, copy.media.season, copy.media.episode, copy.same]
}

test('Describe un episodio para que otra persona encuentre el suyo', () => {
  const on = shelf(season('Los diarios de la boticaria', 3, { duration: 1420.0419 }), {
    'Los diarios de la boticaria': {
      id: 161645,
      mal: 54492,
      title: 'Kusuriya no Hitorigoto',
      aliases: ['The Apothecary Diaries', 'kusuriya no hitorigoto', '', 'A', 'B', 'C'],
      native: '薬屋のひとりごと',
      episodes: 24,
    },
  })
  assert.deepEqual(describe(on.series[0].items[1], on), {
    title: 'Los diarios de la boticaria',
    season: 1,
    episode: 2,
    anilist: 161645,
    mal: 54492,
    names: ['Kusuriya no Hitorigoto', 'The Apothecary Diaries', 'A', 'B'],
    duration: 1420.04,
    total: 24,
  })
  const bare = shelf([file('Sola', 1, { duration: 0 })])
  assert.deepEqual(describe(bare.series[0].items[0], bare), { title: 'Sola', season: 1, episode: 1 })
})

test('La cola anuncia solo los identificadores de capítulos disponibles en el orden de la sala', () => {
  const on = shelf(
    [
      file('Luna', 1, { missing: true }),
      file('Luna', 2, { folder: 2 }),
      file('Luna', 3, { missing: true }),
      file('Luna', 3, { duration: 1460 }),
      file('Luna', 4, { season: 0 }),
      file('Sol', 2),
    ],
    { Luna: { id: 101 } },
  )
  on.unavailable = (m) => m.folder === 2 || m.missing
  const item = (id, episode, extra) => ({
    id,
    by: 'a',
    name: 'Ana',
    episode: { title: 'Luna', season: 1, episode, ...extra },
  })
  const queue = [
    item(80, 1),
    item(3, 2),
    item(44, 3, { title: 'Moon', anilist: 101, duration: 1420 }),
    item(5, 4),
    item(6, 4, { season: 0 }),
    item(7, 3, { anilist: 202 }),
    item(2, 2, { title: 'Sol' }),
    item(1, 3),
  ]
  assert.deepEqual(availableEntries(queue, on), [44, 6, 2, 1])
  const visible = on.series.filter((s) => s.title !== 'Luna')
  assert.deepEqual(availableEntries(queue, { ...on, series: visible }), [2])
  assert.deepEqual(availableEntries(queue, { ...on, series: [] }), [])
})

test('Encuentra la misma temporada por su ficha aunque el título sea otro', () => {
  const on = shelf([...season('Sousou no Frieren', 12), ...season('Otra', 12)], {
    'Sousou no Frieren': { id: 154587, mal: 52991 },
    Otra: { id: 9 },
  })
  const room = { title: 'Frieren', season: 1, episode: 5, duration: 1420 }
  assert.deepEqual(found({ ...room, anilist: 154587 }, on), ['Sousou no Frieren', 1, 5, true])
  assert.deepEqual(found({ ...room, mal: 52991 }, on), ['Sousou no Frieren', 1, 5, true])
  assert.equal(found(room, on), undefined)
  assert.equal(found({ ...room, anilist: 154587, episode: 13 }, on), undefined)
})

test('Compara los títulos sin acentos ni signos y prueba los otros nombres', () => {
  const on = shelf([...season('SPY×FAMILY', 12), ...season('Atelier: Árbol', 3)], {
    'Atelier: Árbol': { id: 0, aliases: ['Tree Workshop'] },
  })
  assert.deepEqual(found({ title: 'Spy x Family', season: 1, episode: 3 }, on), [
    'SPY×FAMILY',
    1,
    3,
    true,
  ])
  assert.deepEqual(found({ title: 'TREE workshop', season: 1, episode: 3 }, on), [
    'Atelier: Árbol',
    1,
    3,
    true,
  ])
  assert.deepEqual(
    found({ title: 'Família', names: ['spy family', 'SPY×FAMILY'], season: 1, episode: 1 }, on),
    ['SPY×FAMILY', 1, 1, true],
  )
})

test('Una segunda temporada puede ser su propia serie', () => {
  const joined = shelf([...season('Mushoku Tensei', 11), ...season('Mushoku Tensei', 12, { season: 2 })])
  for (const title of [
    'Mushoku Tensei Season 2',
    'Mushoku Tensei 2nd Season',
    'Mushoku Tensei - Temporada 2',
    'Mushoku Tensei 2ª temporada',
    'Mushoku Tensei II',
    'Mushoku Tensei S2',
  ]) {
    assert.deepEqual(
      found({ title, season: 1, episode: 4 }, joined),
      ['Mushoku Tensei', 2, 4, true],
      title,
    )
    const apart = shelf([...season('Mushoku Tensei', 11), ...season(title, 12)])
    assert.deepEqual(found({ title: 'Mushoku Tensei', season: 2, episode: 4 }, apart), [
      title,
      1,
      4,
      true,
    ])
    assert.deepEqual(found({ title: 'Mushoku Tensei', season: 1, episode: 4 }, apart), [
      'Mushoku Tensei',
      1,
      4,
      true,
    ])
  }
  const native = shelf(season('無職転生 第2期', 3))
  assert.deepEqual(found({ title: '無職転生', season: 2, episode: 1 }, native), [
    '無職転生 第2期',
    1,
    1,
    true,
  ])
})

test('No confunde dos series con el mismo nombre ni los especiales', () => {
  const on = shelf([...season('Trigun', 12), file('Trigun', 1, { season: 0 })], {
    'Trigun/1': { id: 6 },
  })
  assert.equal(found({ title: 'Trigun', season: 1, episode: 1, anilist: 150 }, on), undefined)
  assert.deepEqual(found({ title: 'Trigun', season: 1, episode: 1, anilist: 6 }, on), [
    'Trigun',
    1,
    1,
    true,
  ])
  assert.deepEqual(found({ title: 'Trigun', season: 0, episode: 1 }, on), ['Trigun', 0, 1, true])
  assert.equal(found({ title: 'Trigun', season: 0, episode: 2 }, on), undefined)
  assert.equal(found({ title: 'Trigun', season: 2, episode: 1 }, on), undefined)
  assert.equal(found({ title: '¿?', season: 1, episode: 1 }, shelf(season('¡!', 1))), undefined)
})

test('Elige la edición de siempre salvo que otra dure lo mismo que la del grupo', () => {
  const usual = file('Nube', 1, { duration: 1500, played: 9, path: 'D:/bd/Nube 1.mkv' })
  const other = file('Nube', 1, { duration: 1421.5, path: 'D:/tv/Nube 1.mkv' })
  const lost = file('Nube', 1, { duration: 1420, missing: true, path: 'D:/x/Nube 1.mkv' })
  const pick = (items, duration) => {
    const copy = findCopy({ title: 'Nube', season: 1, episode: 1, duration }, shelf(items))
    return copy && [copy.media.id, copy.same]
  }
  assert.deepEqual(pick([usual, other, lost], 1500), [usual.id, true])
  assert.deepEqual(pick([usual, other, lost], 1420), [other.id, true])
  assert.deepEqual(pick([usual, other, lost], 1300), [usual.id, false])
  assert.deepEqual(pick([usual, other, lost], undefined), [usual.id, true])
  assert.deepEqual(pick([lost], 1420), [lost.id, true])
  assert.deepEqual(pick([{ ...usual, duration: 0 }], 1300), [usual.id, true])
})

test('Prefiere la serie que tiene el archivo a mano', () => {
  const on = shelf([file('Ola', 1, { missing: true }), file('Ola!', 1)], { Ola: { id: 5 } })
  assert.deepEqual(found({ title: 'Ola', season: 1, episode: 1, anilist: 5 }, on)?.[0], 'Ola!')
})

const chain = {
  1: { episodes: 25, next: 2, romaji: 'Kimetsu' },
  2: { episodes: 11, next: 3, romaji: 'Kimetsu Yuukaku' },
  3: { episodes: 11, romaji: 'Kimetsu Katanakaji' },
}
const asked = []
const detail = async (id) => {
  asked.push(id)
  const { episodes, next, romaji } = chain[id]
  const node = next && { id: next, type: 'ANIME', isAdult: false, format: 'TV' }
  return {
    id,
    idMal: id * 10,
    episodes,
    title: { romaji, english: null, native: null },
    relations: { edges: next ? [{ relationType: 'SEQUEL', node }] : [] },
  }
}
const place = (copy) => copy && [copy.media.title, copy.media.season, copy.media.episode]

test('Traduce la numeración seguida a la de cada temporada con las fichas de AniList', async () => {
  const on = shelf(
    [
      ...season('Kimetsu', 25),
      ...season('Kimetsu', 11, { season: 2 }),
      ...season('Kimetsu Katanakaji', 11),
    ],
    {
      'Kimetsu/1': { id: 1 },
      'Kimetsu/2': { id: 2 },
      'Kimetsu Katanakaji': { id: 3 },
    },
  )
  const room = { title: 'Kimetsu', season: 1, anilist: 1 }
  assert.deepEqual(place(await findRenumbered({ ...room, episode: 30 }, on, detail)), ['Kimetsu', 2, 5])
  assert.deepEqual(place(await findRenumbered({ ...room, episode: 37 }, on, detail)), [
    'Kimetsu Katanakaji',
    1,
    1,
  ])
  // Past the last known season there is nothing safe to propose.
  assert.equal(await findRenumbered({ ...room, episode: 48 }, on, detail), undefined)
  assert.equal(await findRenumbered({ title: 'Kimetsu', season: 1, episode: 30 }, on, detail), undefined)
})

test('Encuentra el episodio en una biblioteca que sigue contando entre temporadas', async () => {
  const on = shelf(season('Kimetsu', 47), { Kimetsu: { id: 1 } })
  const room = { title: 'Kimetsu', season: 2, episode: 5, anilist: 2 }
  assert.deepEqual(place(await findRenumbered(room, on, detail)), ['Kimetsu', 1, 30])
  assert.equal(await findRenumbered({ ...room, episode: 12 }, on, detail), undefined)
  asked.length = 0
  assert.equal(
    await findRenumbered(room, shelf(season('Nube', 47), { Nube: { id: 4 } }), detail),
    undefined,
  )
  assert.deepEqual(asked, [])
})

const link = 'https://rooms.example.org/r/ABCDEFGH#JKMNPQRS'
const invite = { server: 'rooms.example.org', code: 'ABCDEFGH', secret: 'JKMNPQRS' }
test('Lee una invitación de un enlace, de un mensaje o escrita a mano', () => {
  for (const text of [
    link,
    'Entra aquí: ' + link + '.',
    link.toLowerCase(),
    'http://rooms.example.org/r/ABCDEFGH/?x=1#JKMNPQRS',
    'candyplay://join/rooms.example.org/ABCDEFGH#JKMNPQRS',
    'candyplay://join/rooms.example.org/ABCDEFGH/%23JKMNPQRS',
  ])
    assert.deepEqual(readInvite(text), { invite }, text)
  assert.equal(readInvite('https://localhost:8787/r/ABCDEFGH#JKMNPQRS').invite.server, 'localhost:8787')
  for (const text of ['ABCD-EFGH-JKMN-PQRS', 'abcd efgh jkmn pqrs', 'ABCDEFGH–JKMNPQRS'])
    assert.deepEqual(readInvite(text), { invite: { ...invite, server: '' } }, text)
  assert.equal(linkOf(invite), link)
  assert.equal(linkOf({ ...invite, server: '' }), 'ABCD-EFGH-JKMN-PQRS')
  assert.equal(groups('ABCDEFG'), 'ABCD-EFG')
})

test('El código solo nombra el servidor cuando no es el de siempre', () => {
  const plain = 'ABCD-EFGH-JKMN-PQRS'
  assert.equal(codeOf(invite, 'rooms.example.org'), plain)
  assert.equal(codeOf({ ...invite, server: '' }, 'other.example.org'), plain)
  const named = plain + '@rooms.example.org'
  assert.equal(codeOf(invite, 'other.example.org'), named)
  assert.equal(codeOf(invite, null), named)
  for (const text of [
    named,
    ' ' + named.toLowerCase() + ' ',
    'ABCDEFGHJKMNPQRS@https://rooms.example.org/',
  ])
    assert.deepEqual(readInvite(text), { invite }, text)
  assert.equal(readInvite(plain + '@localhost:8787').invite.server, 'localhost:8787')
})

test('El campo se queda con el código aunque se pegue un enlace', () => {
  const usual = 'rooms.example.org'
  const shape = (text, caret = text.length, server = usual) => {
    const { text: shaped, caret: at } = shapeCode(text, caret, server)
    return shaped.slice(0, at) + '|' + shaped.slice(at)
  }
  assert.equal(shape('Entra: ' + link), 'ABCD-EFGH-JKMN-PQRS|')
  assert.equal(shape(link, link.length, 'x.org'), 'ABCD-EFGH-JKMN-PQRS@rooms.example.org|')
  assert.equal(shape('abcde'), 'ABCD-E|')
  // Deleting goes over the dash, and typing in the middle leaves the caret where it was.
  assert.equal(shape('ABCD-'), 'ABCD|')
  assert.equal(shape('ABCDX-EFGH', 5), 'ABCD-X|EFG-H')
  assert.equal(shape('ABXCD-EFGH', 3), 'ABX|C-DEFG-H')
  assert.equal(shape(''), '|')
  // Half an address is left as it is, to see what's wrong.
  assert.equal(shape('https://roo'), 'https://roo|')
})

test('Explica qué le falta a una invitación', () => {
  for (const [text, problem] of [
    ['', 'short'],
    ['ABCD-EF', 'short'],
    ['ABCD-EFGH-JKMN-PQRST', 'long'],
    ['ABCD-EFGH-JKMN-PQR0', 'letters'],
    ['ABCÑ', 'letters'],
    ['https://rooms.example.org/r/ABCDEFGH', 'link'],
    ['https://rooms.example.org/r/ABCDEFGH#JKMNPQRSTU', 'link'],
    ['https://rooms.example.org/r/ABCDEFG0#JKMNPQRS', 'link'],
    ['https://a@b.example.org/r/ABCDEFGH#JKMNPQRS', 'link'],
    ['https://-x.example.org/r/ABCDEFGH#JKMNPQRS', 'link'],
    ['ABCD-EFGH-JKMN-PQRS@', 'link'],
    ['ABCD-EFGH-JKMN-PQRS@a b', 'link'],
    ['ABCD-EFGH-JKMN-PQRS@a.org@b.org', 'link'],
  ])
    assert.deepEqual(readInvite(text), { problem }, text)
})

test('Acepta la dirección de un servidor y descarta lo demás', () => {
  assert.equal(serverName(' https://Rooms.Example.org/ '), 'rooms.example.org')
  assert.equal(serverName('localhost:8787'), 'localhost:8787')
  for (const text of ['', 'a b', 'rooms..org', 'x.org/r', 'x.org:0', 'x.org:70000', 'ñ.org', 'a@b.org'])
    assert.equal(serverName(text), undefined, text)
})

test('Limpia el nombre sin partir letras ni emojis', () => {
  assert.equal(cleanName('  Ana \n  María\u202e '), 'Ana María')
  assert.equal(cleanName('😀'.repeat(30)), '😀'.repeat(24))
  assert.equal(cleanName('a'.repeat(23) + ' b'), 'a'.repeat(23))
})

test('Los ajustes de la sala se guardan limpios', () => {
  const settings = {
    ...clone(defaults),
    roomName: 'Ana',
    roomColor: '#5fc781',
    roomServer: 'x.example.org',
    roomPhoto: '/9j/4AAQSkZJRg==',
  }
  assert.deepEqual(readSettings(serializeSettings(settings)), settings)
  const odd = { roomName: ' A\n', roomColor: 'red', roomServer: 'a b', roomDoor: 'x', roomControl: 1 }
  const { roomName, roomColor, roomServer, roomDoor, roomControl } = readSettings(JSON.stringify(odd))
  assert.deepEqual(
    [roomName, roomColor, roomServer, roomDoor, roomControl],
    ['A', '', '', 'link', 'everyone'],
  )
})

test('Las seis reacciones se cambian sin repetir ninguna', () => {
  assert.deepEqual(put(usual, 0, 'skull'), ['skull', ...usual.slice(1)])
  assert.deepEqual(put(usual, 0, 'wow'), ['wow', 'laugh', 'heart', 'cry', 'fire', 'clap'])
  assert.deepEqual(put(usual, 2, 'wow'), usual)
  const read = (reactions) => readSettings(JSON.stringify({ reactions })).reactions
  const mine = ['skull', 'laugh', 'eyes', 'cry', 'fire', 'popcorn']
  assert.deepEqual(read(mine), mine)
  for (const odd of [
    undefined,
    'heart',
    ['heart'],
    [...mine.slice(1), 'poop'],
    [...mine.slice(1), 'laugh'],
  ])
    assert.deepEqual(read(odd), usual)
})

test('Una foto que no es un JPEG pequeño no se guarda', () => {
  const odd = ['data:image/svg+xml,<svg>', 'iVBORw0KGgo=', '/9j/' + 'A'.repeat(30000), '/9j/"><img>', 7]
  for (const roomPhoto of odd) assert.equal(readSettings(JSON.stringify({ roomPhoto })).roomPhoto, '')
})

const person = (id, extra) => ({
  id,
  name: id.toUpperCase(),
  color: '#ffffff',
  here: true,
  prepared: false,
  player: 'ready',
  match: 'same',
  ...extra,
})
const view = (extra) => ({
  me: 'a',
  host: 'a',
  check: false,
  episode: { title: 'Nube', season: 1, episode: 1, duration: 100, n: 1 },
  phase: 'playing',
  position: 50,
  rate: 2,
  waiting: [],
  people: [person('a'), person('b')],
  last: null,
  ...extra,
})

test('Calcula por dónde va la sala sin salirse del episodio', () => {
  assert.equal(placeOf(view(), 10), 70)
  assert.equal(placeOf(view(), 60), 100)
  assert.equal(placeOf(view({ phase: 'waiting' }), 10), 50)
  assert.equal(placeOf(view({ episode: { duration: 0 } }), 60), 170)
  assert.equal(placeOf(view({ position: -3, phase: 'paused' }), 0), 0)
})

test('Dice qué hace cada persona', () => {
  const now = view({ waiting: ['b'] })
  assert.equal(stateOf(person('b'), now), 'loading')
  assert.equal(stateOf(person('c'), now), 'watching')
  assert.equal(stateOf(person('c', { match: 'different' }), now), 'different')
  assert.equal(stateOf(person('c', { player: 'away' }), now), 'away')
  assert.equal(stateOf(person('c', { player: 'away', match: 'missing' }), now), 'missing')
  assert.equal(stateOf(person('c', { here: false }), now), 'gone')
  assert.equal(
    stateOf(person('c', { prepared: true, player: 'away' }), view({ check: true })),
    'prepared',
  )
  assert.equal(stateOf(person('c'), view({ episode: null })), 'here')
})

test('Dice quién entra y quién sale', () => {
  const before = view()
  const nobody = { came: [], went: [] }
  assert.deepEqual(crossings(null, before), nobody)
  assert.deepEqual(crossings(before, null), nobody)
  assert.deepEqual(crossings(before, view()), nobody)
  assert.deepEqual(crossings(view({ me: 'z' }), before), nobody)
  const next = view({ people: [person('a'), person('c')] })
  assert.deepEqual(crossings(before, next), { came: ['C'], went: ['B'] })
})

test('Reconoce el episodio propio cuando vuelve de la sala', () => {
  const mine = { title: 'Nube', season: 1, episode: 2 }
  assert.ok(sameEpisode(mine, { ...mine, n: 4, names: [] }))
  assert.ok(!sameEpisode(mine, { ...mine, episode: 3 }))
})
