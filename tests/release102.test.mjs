import assert from 'node:assert/strict'
import { test } from 'node:test'
import './texts.mjs'
import { run, skip } from './lua.mjs'
import { chosen, pick, trackLabel } from '../src/lib/tracks.ts'
import { group, nextEpisode } from '../src/lib/series.ts'
import { playbackPlan } from '../src/lib/playbackPlan.ts'
import { suggestion } from '../src/discovery/anime.ts'
import { following } from '../src/lib/alerts.ts'
import { compareLists, changesFor } from '../src/lib/compare.ts'

const media = (episode, extra = {}) => ({
  id: episode,
  episode,
  title: 'Serie',
  season: 1,
  watched: false,
  played: 0,
  position: 0,
  duration: 1440,
  path: 'D:/Serie/' + episode + '.mkv',
  ...extra,
})
const watched = (episode) => media(episode, { watched: true, played: episode, position: 1440 })
const available = (m) => !m.missing
const totalOf = (m) => (m.season === 1 ? 12 : undefined)
const second = media(1, { season: 2, id: 101 })
const first = Array.from({ length: 10 }, (_, i) => watched(i + 1))
const inputs = {
  current: first.at(-1),
  series: [...first, second],
  queue: [],
  usable: available,
  autoNext: true,
  skipExtras: true,
  totalOf,
}

test('Los avisos, Inicio y el reproductor respetan los episodios que faltan al final de la temporada', () => {
  const [s] = group(inputs.series, [], available, { totalOf })
  const expected = 'Faltan los episodios 11 y 12'
  assert.equal(s.current.episode, 10)
  assert.equal(s.gap, expected)
  assert.equal(following(s, () => false, totalOf).episode, 11)
  assert.equal(playbackPlan(inputs).options.next.gap, expected)
  const current = { ...s.current, position: 1420, watched: false }
  assert.equal(
    suggestion({ ...s, current }, () => false, totalOf),
    undefined,
  )
  for (const n of [1, 13]) {
    const next = { ...second, episode: n }
    const last = watched(12)
    assert.deepEqual(nextEpisode([last, next], last, available, totalOf), { media: next })
  }
  assert.equal(nextEpisode(inputs.series, inputs.current, available, () => undefined).gap, undefined)
  const [fixed] = group([...inputs.series, media(11), media(12)], [], available, { totalOf })
  assert.equal(fixed.current.episode, 11)
  assert.equal(fixed.gap, undefined)
})

test('Un hueco entre temporadas detiene la cuenta atrás salvo para la cola explícita', { skip }, () => {
  for (const queued of [false, true]) {
    const { options } = playbackPlan({ ...inputs, queue: queued ? [second] : [] })
    const result = run(
      `
      local E = require 'episode'
      S.ended=true
      S.card={kind='next',done=true}
      E.arm()
      B.write('result.json',{till=S.card.till or false})
    `,
      { opts: options },
    )
    assert.equal(result.till, queued ? 8 : false)
  }
})

test('El relleno omitido no reaparece en Inicio ni se importa como visto', async () => {
  const extras = { omit: (m) => m.episode === 2 }
  const items = [watched(1), media(2), watched(3)]
  const [s] = group(items, [], available, extras)
  assert.equal(s.status, 'finished')
  assert.equal(s.items[1].omitted, true)
  assert.equal(s.items[1].watched, false)
  assert.equal(items[1].omitted, undefined)
  const [active] = group([watched(1), media(2), media(3)], [], available, extras)
  assert.equal(active.current.episode, 3)
  assert.equal(
    following(
      active,
      () => false,
      () => 3,
    ).episode,
    3,
  )
  const [tail] = group([watched(1), media(2), second], [], available, extras)
  assert.equal(
    following(
      tail,
      () => false,
      () => 2,
    ).local,
    second,
  )
  const [later] = group([watched(1), media(2), media(3)], [], available, {
    omit: (m) => m.episode === 3,
  })
  assert.equal(later.items[2].omitted, undefined)
  const [again] = group(items)
  assert.equal(again.current.episode, 2)
  const local = { title: 'Serie', season: 1, total: 3, anilist: 7, items: s.items }
  const remote = { id: 7, title: 'Serie', total: 3, malId: null, progress: 3, status: 'finished' }
  const lookup = async () => assert.fail('No necesita conexión')
  assert.deepEqual((await compareLists([local], null, [remote], lookup)).rows, [])
  const partial = await compareLists([{ ...local, items: active.items }], null, [remote], lookup)
  assert.deepEqual(
    changesFor(partial.rows[0]).incoming.map((m) => m.episode),
    [3],
  )
  for (const extra of [{ position: 10 }, { missing: true }, { played: 42 }]) {
    const [s] = group([watched(1), media(2, extra), watched(3)], [], available, extras)
    assert.equal(s.status, 'watching')
    assert.equal(s.items[1].omitted, undefined)
  }
})

const sub = (id, lang, title = 'Full', forced = false) => ({
  id,
  type: 'sub',
  lang,
  title,
  forced,
  default: forced,
})
test('La preferencia de subtítulos conserva la variante y distingue las pistas con diálogo', () => {
  const wanted = chosen(sub(1, 'es-419'))
  const tracks = [sub(1, 'es-ES'), sub(2, 'es-419')]
  assert.equal(pick(tracks, 'sub', wanted, 'spa').id, 2)
  assert.equal(pick([tracks[0], sub(2, 'spa', 'Español latino')], 'sub', wanted, 'spa').id, 2)
  const signs = sub(1, 'es-419', 'Signs & Songs', true)
  const full = sub(2, 'es-ES', 'Full Dialogue + Signs & Songs')
  assert.equal(trackLabel(full), 'Español completo')
  assert.equal(pick([signs, full], 'sub', wanted, 'spa'), full)
  assert.equal(pick([signs, full], 'sub', chosen(signs), 'spa'), signs)
  assert.equal(pick([sub(3, 'en')], 'sub', undefined, 'spa'), undefined)
  assert.equal(pick([sub(3, 'es', 'Diálogo y carteles'), signs], 'sub', undefined, 'spa').id, 3)
})

test('mpv guarda la región y no confunde los diálogos con carteles', { skip }, () => {
  run(`
    local T,A=require 'tracks',require 'actions'
    local function sub(id,lang,title,forced)
      return {id=id,type='sub',lang=lang,title=title,forced=forced,default=forced}
    end
    A.pick(sub(1,'es-419','Full'))
    assert(S.choice.sub.region=='419')
    values['track-list']={sub(1,'es-ES','Full'),sub(2,'es-419','Full')}
    T.select('sub',S.choice.sub,'spa')
    assert(values.sid=='2')
    values['track-list']={sub(1,'es-419','Signs & Songs',true),sub(2,'es-ES','Full Dialogue + Signs & Songs',false)}
    assert(T.select('sub',S.choice.sub,'spa') and values.sid=='2')
    assert(T.select('sub',nil,'spa') and values.sid=='2')
    assert(T.label(values['track-list'][2])=='Español completo')
    assert(not T.signs(sub(3,'spa','DIÁLOGO Y CARTELES',false)))
  `)
})

test(
  'Si falta la variante guardada, mpv avisa qué subtítulos eligió y cómo cambiarlos',
  { skip },
  () => {
    run(`
    local loaded
    mp.register_idle = function() end
    mp.set_mouse_area = function() end
    mp.register_event = function(name, fn) if name=='file-loaded' then loaded=fn end end
    require 'player'
    S.choice.sub = {lang='spa',region='419',title='Full',signs=false}
    values['track-list'] = {{type='sub',lang='es-ES',title='Full',id=2}}
    loaded()
    assert(values.sid=='2' and S.toast and S.toast.text:find('Español completo') and S.toast.text:find('Pulsa S'))
  `)
  },
)

test(
  'Los capítulos de historia entre créditos conservan sus escenas y las marcas manuales',
  { skip },
  () => {
    run(`
    B.session.found={ending={from=1320,to=1440}}
    local M=require 'marks'
    S.duration=1440
    for _,name in ipairs({'Post-Credits Scene','After Credits','Mid-Credits','Escena poscréditos','Escena post créditos','Tras los créditos','DESPUÉS DE LOS CRÉDITOS','Mid–Credits','During Credits'}) do
      observed['chapter-list'](nil,{{title='ED 2',time=1320},{title=name,time=1410}})
      S.position=1321
      assert(M.target().to==1410)
      S.position=1411
      assert(not M.target(),name)
      observed['chapter-list'](nil,{{title=name,time=1410}})
      assert(not M.target())
    end
    observed['chapter-list'](nil,{{title='ED',time=1320},{title='Mid Credits',time=1350},{title='Credits',time=1390},{title='Preview',time=1430}})
    S.position=1360
    assert(not M.target())
    S.position=1391
    assert(M.target().to==1430)
    S.position=1431
    assert(M.target().kind.id=='preview')
    M.set('ending','from',1350)
    S.position=1360
    assert(M.target().source=='own')
  `)
  },
)

test('Ocultar spoilers cancela miniaturas futuras y mantiene las ya alcanzadas', { skip }, () => {
  for (const spoilers of [true, false]) {
    const r = run(
      `
      local M=require 'thumbs'
      S.duration=1440
      S.moved(120)
      M.show(90,200,400)
      M.show(1320,200,400)
      expire(0.1)
      local future=#opened
      if opened[1] then opened[1].done() end
      S.moved(20)
      M.show(90,200,400)
      expire(0.1)
      B.write('result.json',{future=future,previous=#opened-future})
    `,
      { opts: { spoilers, thumbs: 'local' } },
    )
    assert.deepEqual(r, { future: spoilers ? 0 : 1, previous: 1 })
  }
})
