import { test } from 'node:test'
import assert from 'node:assert/strict'
import { missingEpisodes, readPlaylists, rememberQueue, recoverQueue } from '../src/lib/collection.ts'
import { aired, continuations } from '../src/lib/continuations.ts'
import { readSettings, serializeSettings } from '../src/lib/settings.ts'
import { run, skip } from './lua.mjs'

test('Faltantes distingue huecos, archivos movidos, discos desconectados y extras', () => {
  const items = [
    { season: 1, episode: 2 },
    { season: 1, episode: 4, missing: true },
    { season: 1, episode: 5, offline: true },
    { season: 2, episode: 6 },
    { season: 2, episode: 7 },
    { season: 0, episode: 30 },
  ]
  const result = missingEpisodes(
    [{ items }],
    (m) => !!m.offline,
    (m) => (m.season === 2 ? 10 : 5),
  )
  assert.deepEqual(
    result.map((g) => [g.reason, g.from, g.to]),
    [
      ['gap', 1, 1],
      ['gap', 3, 3],
      ['lost', 4, 4],
      ['offline', 5, 5],
      ['gap', 8, 10],
    ],
  )
  assert.deepEqual(
    missingEpisodes(
      [{ items: [] }],
      () => false,
      () => 0,
    ),
    [],
  )
})

test('Una unidad desconectada se puede reintentar por bloque de episodios', () => {
  const items = [1, 2, 3, 4].map((episode) => ({ episode, season: 1, folder: episode === 4 ? 2 : 1 }))
  const blocks = missingEpisodes(
    [{ items }],
    () => true,
    () => 4,
  )
  assert.deepEqual(
    blocks.map((g) => [g.from, g.to]),
    [
      [1, 3],
      [4, 4],
    ],
  )
})

test('Las listas sobreviven al reinicio y a cambios de ruta sin cargar un ID reciclado', () => {
  const first = { path: 'D:/A.mkv', id: 1, episodeId: 14 },
    second = { path: 'D:/B.mkv', id: 2, episodeId: 15 }
  const saved = rememberQueue('  Favoritos  ', [second, first])
  const [list] = readPlaylists(JSON.stringify([saved]))
  assert.equal(list.name, 'Favoritos')
  assert.deepEqual(readPlaylists(JSON.stringify([list, list])), [list])
  assert.deepEqual(recoverQueue(list, [first, { ...second, missing: true }]), { ids: [1], missing: 1 })
  assert.deepEqual(
    recoverQueue(list, [first, second], (m) => m.id === 1),
    { ids: [2], missing: 1 },
  )
  assert.deepEqual(
    recoverQueue(list, [
      { ...first, path: 'E:/A.mkv' },
      { ...second, id: 8 },
    ]),
    { ids: [8, 1], missing: 0 },
  )
  assert.deepEqual(recoverQueue(list, [{ ...first, path: 'E:/Otro.mkv', episodeId: 63 }]), {
    ids: [],
    missing: 2,
  })
  for (const raw of ['no', '{}', '[null]', '[{"name":"a","files":[{}]}]', null])
    assert.deepEqual(readPlaylists(raw), [])
})

test('Las secuelas excluyen títulos locales, pendientes, duplicados, adultos, manga y futuros', () => {
  const edge = (id, other = {}) => ({
    relationType: 'SEQUEL',
    node: { type: 'ANIME', status: 'FINISHED', id, ...other },
  })
  const edges = [
    edge(2),
    edge(3),
    edge(3),
    edge(4),
    edge(5, { status: 'NOT_YET_RELEASED' }),
    edge(6, { isAdult: true }),
    edge(7, { type: 'MANGA' }),
    { ...edge(8), relationType: 'PREQUEL' },
    null,
  ]
  const source = { id: 1, relations: { edges } }
  assert.deepEqual(
    continuations([source, { id: 2 }], (c) => c.id === 4),
    [{ source, anime: edges[1].node }],
  )
  assert.equal(
    aired({ status: 'RELEASING', episodes: 12, nextAiringEpisode: { episode: 8, airingAt: 90 } }, 80000),
    7,
  )
  assert.equal(aired({ status: 'FINISHED', episodes: 12 }, 80000), 12)
  assert.equal(aired({ status: 'NOT_YET_RELEASED', episodes: 12 }, 80000), 0)
})

test('Los capítulos conservan campos vacíos y recuperan valores inválidos', () => {
  const prefs = readSettings('{"introWords":"","endingWords":false,"previewWords":"teaser"}')
  assert.equal(prefs.introWords, '')
  assert.equal(prefs.endingWords, readSettings(null).endingWords)
  assert.equal(readSettings(serializeSettings(prefs)).previewWords, 'teaser')
})

test(
  'mpv reconoce capítulos configurados como texto literal, abreviaturas y resúmenes',
  { skip },
  () => {
    const found = run(
      `
    local marks=require 'marks'
    S.duration=120
    observed['chapter-list'](nil,{{title='Shopping',time=0},{title='Op2',time=10},
      {title='Previously',time=20},{title='ending',time=30},{title='intro',time=40},
      {title='Avance [1]',time=50},{title='Avance 1',time=60}})
    local all={}
    for _,v in ipairs(marks.all()) do all[v.kind.id]={v.from,v.to} end
    B.write('result.json',all)
  `,
      { opts: { introWords: ' op ', endingWords: '', previewWords: 'avance [1]' } },
    )
    assert.deepEqual(found, { intro: [10, 20], recap: [20, 30], preview: [50, 60] })
  },
)

test('Personajes se consulta una vez al abrir y limpia los retratos al cerrar', { skip }, () => {
  const result = run(`
    B.session.cast=true
    local panels=require 'panels'
    local W=require 'widgets'
    local asked,shown,removed=0,0,0
    B.notify=function(k) if k=='request-cast' then asked=asked+1 end end
    local cmd=mp.commandv
    mp.commandv=function(k,...) if k=='overlay-add' then shown=shown+1 elseif k=='overlay-remove' then removed=removed+1 else cmd(k,...) end end
    panels.open('cast')
    panels.draw()
    messages['candy-cast']('{"names":["Nori","Kai"]}')
    messages['candy-cast']('{"photo":1}')
    panels.draw()
    panels.draw()
    panels.close()
    B.write('result.json',{asked,shown,removed})
  `)
  assert.deepEqual(result, [1, 1, 1])
})
