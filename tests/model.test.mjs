import { test } from 'node:test'
import assert from 'node:assert/strict'
import { locales } from './texts.mjs'
import { readFileSync } from 'node:fs'
import { artKey, example, showcase, backdrop } from '../src/lib/example.ts'
import { group, nextEpisode, find, passed, sameEdition } from '../src/lib/series.ts'
import {
  clock,
  description,
  dayInSentence,
  dayName,
  episodeTitle,
  hour,
  place,
} from '../src/lib/format.ts'
import { decimal, speak } from '../src/lib/i18n.ts'
import { pick, chosen, trackLabel, trackNote } from '../src/lib/tracks.ts'
import { keyName, keyCaps } from '../src/lib/shortcuts.ts'
import {
  readSettings,
  serializeSettings,
  defaults,
  roomSettings,
  sections,
} from '../src/lib/settings.ts'
import { advice, describe, even, room, sameScreen } from '../src/lib/picture.ts'
const base = example(0).items[0]
const ep = (season, episode, extra = {}) => ({
  ...base,
  id: season * 100 + episode,
  season,
  episode,
  watched: false,
  played: 0,
  position: 0,
  missing: false,
  ...extra,
})
test('La muestra reproduce el recorrido aprobado', () => {
  const all = group(example(0).items)
  assert.equal(all.length, 45)
  assert.equal(all.filter((s) => s.status === 'watching').length, 6)
  assert.equal(all[0].title, 'Frieren')
  assert.equal(clock(all[0].current.position), '08:14')
  assert.deepEqual(description(all[0]), ['T2 E7', '15 min restantes'])
  assert.equal(episodeTitle(all[0].current), 'Frieren / Temporada 2, episodio 7')
  assert.equal(place(ep(0, 3)), 'Especial 3')
  assert.deepEqual(description({ ...all[0], status: 'finished' }), ['Terminada'])
})
test('El siguiente capítulo respeta el orden de las temporadas y omite copias', () => {
  const a = ep(2, 1, { watched: true, played: 5 })
  const b = ep(3, 1)
  const [s] = group([b, a, { ...a, id: 0 }])
  assert.equal(nextEpisode(s.items, a).media, b)
  assert.equal(s.current, b)
  assert.equal(nextEpisode(s.items, b), undefined)
})
test('Un hueco se anuncia antes de abrir el siguiente', () => {
  const gap = (from, ...rest) => nextEpisode([from, ...rest], from, (e) => !e.missing)?.gap
  assert.equal(gap(ep(1, 6), ep(1, 7)), undefined)
  assert.equal(gap(ep(1, 6), ep(1, 8)), 'Falta el episodio 7')
  assert.equal(gap(ep(1, 6), ep(1, 7, { missing: true }), ep(1, 8)), 'Falta el episodio 7')
  assert.equal(gap(ep(1, 6), ep(1, 9)), 'Faltan los episodios 7 y 8')
  assert.equal(gap(ep(1, 6), ep(1, 12)), 'Faltan los episodios 7 a 11')
  assert.equal(gap(ep(1, 12), ep(2, 1)), undefined)
  assert.equal(gap(ep(1, 12), ep(2, 13)), undefined)
  assert.equal(gap(ep(1, 12), ep(2, 3)), 'Faltan los episodios 1 y 2')
  assert.equal(gap(ep(1, 12), ep(3, 1)), 'Falta la temporada 2')
  assert.equal(gap(ep(1, 11), ep(1, 12, { missing: true }), ep(2, 1)), 'Falta el episodio 12')
})
test('Los especiales quedan aparte y repasar un episodio no mueve Continuar', () => {
  const list = [ep(0, 1), ep(1, 10), ep(1, 2), ep(1, 11)]
  const [s] = group(list)
  assert.deepEqual(
    s.items.map((m) => [m.season, m.episode]),
    [
      [1, 2],
      [1, 10],
      [1, 11],
      [0, 1],
    ],
  )
  assert.equal(s.current.episode, 2)
  assert.equal(nextEpisode(s.items, ep(1, 11)), undefined)
  const [done] = group([ep(1, 1, { watched: true, played: 3 }), ep(0, 1)])
  assert.equal(done.status, 'finished')
  const [again] = group([
    ep(1, 1, { watched: true, played: 3, reviewed: 99 }),
    ep(1, 2, { watched: true, played: 4 }),
    ep(1, 3, { played: 5, position: 60 }),
  ])
  assert.equal(again.current.episode, 3)
})
test('Varios archivos de un episodio ocupan una fila y comparten el progreso', () => {
  const file = (id, episode, folder, extra) =>
    ep(1, episode, { id, path: `D:\\${folder}\\${episode}.mkv`, ...extra })
  const seen = file(2, 1, '1080p', { watched: true, played: 5 })
  const [s] = group([
    file(1, 1, '720p'),
    seen,
    file(3, 2, '720p'),
    file(4, 2, '1080p'),
    file(5, 3, '720p'),
  ])
  assert.deepEqual(
    s.items.map((m) => [m.id, m.variants?.length]),
    [
      [2, 2],
      [4, 2],
      [5, undefined],
    ],
  )
  assert.equal(s.current.id, 4)
  // The next unplayed episode follows the edition selected for this one.
  assert.equal(sameEdition(s.items[1], file(1, 1, '720p'), () => true).id, 3)
  // Resume in the available file at the missing version's last position.
  const [moved] = group([
    file(1, 1, '720p', { position: 10, played: 1 }),
    file(2, 1, '1080p', { position: 300, played: 5, missing: true }),
  ])
  assert.deepEqual([moved.current.id, moved.current.position], [1, 300])
})
test('Una serie en pausa conserva el minuto y sale de En curso', () => {
  const items = [ep(1, 1, { watched: true, played: 3 }), ep(1, 2, { played: 5, position: 60 })]
  const [s] = group(items, [{ title: base.title.toUpperCase(), paused: true, cover: null }])
  assert.deepEqual([s.status, s.current.position], ['paused', 60])
  assert.deepEqual(description(s), ['T1 E2', 'En pausa'])
  const [quiet] = group(items.map((m) => ({ ...m, played: 0 })))
  assert.deepEqual([quiet.status, quiet.current.episode], ['watching', 2])
})
test('Portadas por nombre y alias sin coincidencias parciales', () => {
  assert.equal(artKey('Sousou no Frieren'), 'art3')
  assert.equal(artKey('Spy x Family'), 'm2')
  assert.equal(artKey('Una serie'), undefined)
  assert.equal(clock(3724), '1:02:04')
})
const sub = (id, title, extra = {}) => ({
  type: 'sub',
  id,
  lang: 'es',
  title,
  codec: 'ass',
  default: false,
  forced: false,
  external: false,
  channels: 0,
  ...extra,
})
test('El diálogo se reconoce aunque cambie el orden de las pistas', () => {
  const full = sub(1, 'Completos')
  const signs = sub(2, 'Carteles y canciones', { default: true })
  assert.equal(pick([signs, full], 'sub', undefined, 'spa'), full)
  const other = [sub(1, 'Signs'), sub(2, 'Full [Grupo]')]
  assert.equal(pick(other, 'sub', chosen(full), 'spa').id, 2)
  assert.equal(pick(other, 'sub', chosen(signs), 'spa').id, 1)
  assert.equal(pick(other, 'sub', { off: true }, 'spa'), undefined)
  assert.equal(trackLabel(full), 'Español completo')
  assert.equal(trackLabel(signs), 'Español (Solo carteles y canciones)')
  assert.equal(trackLabel({ ...signs, lang: '' }), 'Solo carteles y canciones')
  assert.equal(trackLabel(sub(3, 'Grupo')), 'Español (Grupo)')
  assert.equal(trackNote({ type: 'audio', codec: 'aac', channels: 6 }), '5.1 AAC')
  assert.equal(trackLabel(sub(3, '', { lang: 'es-419' })), 'Español latino')
  assert.equal(trackLabel(sub(4, '', { lang: '' })), 'Pista 4')
  // The language is free text inside the video file.
  for (const lang of ['constructor', '__proto__', 'toString'])
    assert.equal(trackLabel(sub(5, '', { lang })), lang.split('_')[0].toUpperCase() || 'Pista 5')
})
test('La búsqueda encuentra series, alias, archivos y carpetas', () => {
  const { items } = example(0)
  const all = group(items)
  assert.equal(find(all, items, 'sousou').series[0].title, 'Frieren')
  const frieren = find(all, items, 'frieren')
  assert.deepEqual(
    frieren.files.map((m) => m.episode),
    [7],
  )
  assert.equal(find(all, items, 'sin clasificar').files[0].title, 'T02E09')
  assert.equal(find(all, items, 'tren').series.length, 0)
  assert.equal(find(all, items, ' ¿? ').files.length, 0)
})
test('Las teclas usan los nombres de mpv', () => {
  const press = (key, mods = {}) =>
    keyName({ key, ctrlKey: false, altKey: false, shiftKey: false, ...mods })
  assert.equal(press('K', { ctrlKey: true }), 'Ctrl+k')
  assert.equal(press('o', { ctrlKey: true, shiftKey: true }), 'Ctrl+O')
  assert.equal(press('ArrowLeft', { shiftKey: true }), 'Shift+LEFT')
  assert.equal(press('?', { shiftKey: true }), '?')
  assert.equal(press('Shift', { shiftKey: true }), '')
  assert.deepEqual(keyCaps('Ctrl+O'), ['Ctrl', 'Mayús', 'O'])
  assert.deepEqual(keyCaps('Ctrl++'), ['Ctrl', '+'])
})
test('Compartir en Discord requiere activarlo en Integraciones', () => {
  assert.equal(readSettings(null).discord, false)
  assert.equal(readSettings('{"metadata":true}').discord, false)
  assert.equal(readSettings('{"discord":true}').discord, true)
  assert.equal(readSettings('{"discord":"false"}').discord, false)
  assert.ok(!('discordId' in readSettings('{"discordId":"anterior"}')))
  assert.ok(sections.integrations.includes('discord'))
})
test('Ocultar Discord al pausar es opcional y se guarda con los ajustes de integraciones', () => {
  assert.equal(readSettings('{"discord":true}').discordHidePaused, false)
  assert.equal(readSettings('{"discordHidePaused":true}').discordHidePaused, true)
  assert.equal(readSettings('{"discordHidePaused":"false"}').discordHidePaused, false)
  assert.equal(readSettings('{"discordInvite":"true"}').discordInvite, false)
  assert.equal(readSettings('{"discordInvite":true}').discordInvite, true)
  assert.ok(sections.integrations.includes('discordHidePaused'))
  assert.ok(sections.integrations.includes('discordInvite'))
})
test('Discord remembers a single anime catalog', () => {
  assert.equal(readSettings(null).discordCatalog, 'anilist')
  assert.equal(readSettings('{"discordCatalog":"both"}').discordCatalog, 'anilist')
  assert.equal(readSettings('{"discordCatalog":"mal"}').discordCatalog, 'mal')
  assert.ok(sections.integrations.includes('discordCatalog'))
})
test('Las miniaturas de Discord son opcionales y se puede impedir que suban fotogramas', () => {
  assert.equal(readSettings('{"discord":true}').discordThumbs, false)
  assert.equal(readSettings('{"discordThumbs":true}').discordThumbs, true)
  assert.equal(readSettings(null).discordUpload, false)
  assert.equal(readSettings('{"discordThumbs":true}').discordUpload, false)
  assert.equal(readSettings('{"discordUpload":"true"}').discordUpload, false)
  assert.equal(readSettings('{"discordUpload":true}').discordUpload, true)
  assert.equal(readSettings('{"discordUpload":false}').discordUpload, false)
  for (const key of ['discordThumbs', 'discordUpload']) assert.ok(sections.integrations.includes(key))
})
test('La barra dura dos segundos por defecto y solo se migra una vez el valor anterior', () => {
  assert.equal(readSettings(null).hide, 2)
  assert.equal(readSettings('{"hide":3}').hide, 2)
  for (const hide of [1, 2, 5, 8]) assert.equal(readSettings(JSON.stringify({ hide })).hide, hide)
  const selected = { ...defaults, hide: 3 }
  assert.deepEqual(readSettings(serializeSettings(selected)), selected)
})
test('Los ajustes de la versión anterior se conservan', () => {
  const s = readSettings('{"skin":"auto","volume":35,"keys":{"next":"b"}}')
  assert.deepEqual(
    [s.skin, s.skinAuto, s.volume, s.keys.next, s.keys.pause],
    ['midnight', true, 35, 'b', 'SPACE'],
  )
  assert.equal(s.keys.defect, '')
  assert.equal(readSettings('{}').keys.defect, 'b')
  assert.deepEqual(readSettings('no es json'), defaults)
  const now = new Date(2026, 11, 22, 1).getTime()
  assert.equal(dayName(new Date(2026, 11, 21, 23).getTime(), now), 'Ayer')
})
test('Las fechas, las horas y los subtítulos siguen al idioma', async () => {
  const now = new Date(2026, 11, 24, 20, 14).getTime()
  const day = new Date(2026, 11, 3).getTime()
  const subs = async (language) => (await import('../src/lib/settings.ts?' + language)).defaults.subs
  const yesterday = new Date(2026, 11, 23).getTime()
  const monday = new Date(2026, 11, 21).getTime()
  for (const country of ['es-CL', 'es-ES', 'es-MX']) {
    speak('es', locales, [country])
    assert.deepEqual([hour(now), dayName(day, now)], ['20:14', '3 de diciembre'])
    assert.deepEqual([decimal(1.25), decimal(2, 1)], ['1,25', '2,0'])
    assert.deepEqual([dayName(monday, now), dayInSentence(monday, now)], ['Lunes', 'lunes'])
  }
  assert.equal(await subs('es'), 'spa')
  speak('en', locales, ['es-CL', 'en-US'])
  assert.match(hour(now), /^8:14\sPM$/)
  assert.equal(dayName(day, now), 'December 3')
  assert.deepEqual([dayInSentence(monday, now), dayInSentence(yesterday, now)], ['Monday', 'yesterday'])
  assert.equal(decimal(1.25), '1.25')
  assert.deepEqual(description(group(example(0).items)[0]), ['S2 E7', '15 min left'])
  assert.equal(place(ep(2, 7)), 'Season 2, Episode 7')
  assert.equal(await subs('en'), 'eng')
  speak('fr', locales)
  assert.equal(await subs('fr'), 'auto')
  speak('es', locales)
})
test('La recomendación de imagen depende de la pantalla y de la tarjeta gráfica', () => {
  const costs = (lines) => [
    { mode: 'off', ms: 0.4 },
    { mode: 'lines', ms: lines },
  ]
  const m = (hz, lines) => ({ cards: 'RTX', width: 1920, height: 1080, hz, costs: costs(lines) })
  for (const hz of [120, 143, 144, 239, 240]) assert.equal(even(hz), true, String(hz))
  for (const hz of [59, 60, 75, 165]) assert.equal(even(hz), false, String(hz))
  assert.equal(describe(m(239, 5)), 'RTX (1920 × 1080, 240 Hz)')
  assert.equal(describe(m(0, 5)), 'RTX (1920 × 1080)')
  assert.deepEqual(advice(m(239, 5)), { smooth: false, scale: 'lines' })
  assert.deepEqual(advice(m(239, 5), true), { smooth: true, scale: 'lines' })
  assert.deepEqual(advice(m(60, 25)), { smooth: true, scale: 'off' })
  assert.deepEqual(advice(m(0, null)), { smooth: false, scale: 'off' })
  assert.equal(room({ mode: 'lines', ms: 25 }), 'Va justo')
  assert.equal(sameScreen(m(60, 1), m(60, 9)), true)
  assert.equal(sameScreen(m(60, 1), m(144, 1)), false)
})

test('Cada preferencia pertenece a una única sección al restablecerla', () => {
  const all = [...Object.values(sections).flat(), ...roomSettings]
  assert.deepEqual(all.sort(), Object.keys(defaults).sort())
  assert.ok(sections.about.includes('updates'))
  assert.ok(sections.library.includes('spoilers'))
  assert.ok(sections.picture.includes('lossless'))
})
test('Los episodios anteriores al último empezado dejan de ser spoilers', () => {
  const before = (...items) => passed(group(items)[0].items).map((m) => [m.season, m.episode])
  const sorted = (...items) => before(...items).sort((a, b) => a[0] - b[0] || a[1] - b[1])
  const fresh = { watched: false, position: 0, played: 0 }
  const now = { ...fresh, position: 1247, played: 5 }
  assert.deepEqual(sorted(ep(1, 7, fresh), ep(1, 8, fresh), ep(1, 9, now), ep(1, 10, fresh)), [
    [1, 7],
    [1, 8],
  ])
  assert.deepEqual(sorted(ep(1, 1, fresh), ep(2, 1, now), ep(2, 2, fresh)), [[1, 1]])
  // Specials and regular episodes are independent.
  assert.deepEqual(sorted(ep(1, 1, fresh), ep(0, 1, fresh), ep(0, 2, now)), [[0, 1]])
  assert.deepEqual(sorted(ep(1, 1, fresh), ep(1, 2, now), ep(0, 1, fresh)), [[1, 1]])
  assert.deepEqual(before(ep(1, 1, fresh), ep(1, 2, fresh)), [])
})

test('Las vistas rotan sin separar títulos, portadas ni fondos de la biblioteca', () => {
  const assets = JSON.parse(readFileSync(new URL('../scripts/art.json', import.meta.url), 'utf8'))
  const files = new Set(Object.keys(assets).map((name) => '/art/' + name.replace(/\.\w+$/, '.avif')))
  const { seasons, items } = example(0)
  const titles = new Set()
  for (let day = 0; day < seasons.length; day++) {
    const entry = showcase(0, day)
    titles.add(entry.title)
    assert.equal(entry.poster, '/art/' + artKey(entry.title) + '.avif')
    for (const alias of entry.aliases) assert.equal(artKey(alias), entry.id)
    assert.equal(showcase(1, day), showcase(0, day + 1))
  }
  assert.deepEqual(titles, new Set(seasons.map((s) => s.title)))
  for (const { sample } of items) {
    if (!sample) continue
    for (const path of [sample.poster, sample.banner, sample.day, sample.frame, sample.logo])
      if (path) assert.ok(files.has(path), path)
  }
  const leads = new Set()
  for (let day = 0; day < 14; day++) {
    const [lead, ...rest] = group(example(day).items)
    leads.add(lead.title)
    const watching = (all) => all.filter((s) => s.status === 'watching').map((s) => s.title)
    const tomorrow = new Set(watching(group(example(day + 1).items).slice(1)))
    assert.ok(watching(rest).filter((title) => tomorrow.has(title)).length <= 1)
    for (const n of [6, 7]) assert.ok(backdrop(0, day).frames.get(n))
    assert.equal(lead.title, backdrop(0, day).title)
    assert.ok(lead.current.sample.banner)
    assert.equal(lead.current.season, backdrop(0, day).season)
    assert.notEqual(lead.title, backdrop(1, day).title)
  }
  assert.equal(leads.size, 14)
})
