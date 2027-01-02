import { test } from 'node:test'
import assert from 'node:assert/strict'
import { run, skip } from './lua.mjs'
import {
  localParts,
  partProgress,
  routeParts,
  relatedParts,
  members,
  seriesKey,
  yearStats,
} from '../src/lib/shelves.ts'

test('Las colecciones manuales siguen la identidad y las inteligentes reaccionan al estado y género', () => {
  const current = { seriesId: 4, season: 1, title: 'Serie' }
  const s = { title: 'Nombre nuevo', status: 'watching', current, items: [current, current] }
  const list = {
    selected: [seriesKey(current)],
    smart: false,
    status: 'watching',
    limit: 2,
    genre: 'Drama',
  }
  const art = () => ({ genres: ['Drama'] })
  assert.deepEqual(members(list, [s], art), [s])
  list.smart = true
  assert.deepEqual(members(list, [s], art), [s])
  assert.deepEqual(members(list, [{ ...s, status: 'finished' }], art), [])
  assert.deepEqual(
    members(list, [s], () => null),
    [],
  )
  assert.deepEqual(members(list, [{ ...s, items: [...s.items, current] }], art), [])
})

test('El orden intercala películas y OVA, mantiene ausencias y permite separar cronología y emisión', () => {
  const series = [
    {
      items: [
        { title: 'A', seriesId: 1, season: 1 },
        { title: 'A', seriesId: 1, season: 2 },
        { title: 'A', seriesId: 1, season: 0, kind: 'OVA', id: 19 },
        { title: 'A', seriesId: 1, season: 0, kind: 'OP', id: 20 },
      ],
    },
  ]
  const art = (m) => ({
    selection: { source: 'anilist', id: m.season },
    linkedId: m.season,
    year: m.season === 1 ? 2010 : 2014,
  })
  const card = (id, year) => ({
    id,
    type: 'ANIME',
    title: { romaji: 'Movie' },
    startDate: { year, month: 5, day: 2 },
  })
  const remote = relatedParts([
    {
      ...card(1, 2010),
      relations: {
        edges: [
          { relationType: 'SIDE_STORY', node: card(4, 2011) },
          { relationType: 'SEQUEL', node: card(2, 2014) },
          { relationType: 'SIDE_STORY', node: { ...card(7, 2011), isAdult: true } },
        ],
      },
    },
  ])
  const local = localParts(series, art)
  const route = {
    mode: 'air',
    added: [],
    remote,
    omitted: [],
    order: ['id:1/2'],
    chronology: ['anime:4'],
  }
  const parts = () => routeParts(local, 'id:1', route)
  assert.deepEqual(
    parts().map((p) => p.key),
    ['id:1/1', 'anime:4', 'id:1/2', 'id:1/e19'],
  )
  assert.equal(parts()[1].items.length, 0)
  route.mode = 'custom'
  assert.equal(parts()[0].key, 'id:1/2')
  route.mode = 'story'
  assert.equal(parts()[0].key, 'anime:4')
})

test('El orden señala el hueco exacto sin saltarlo ni inventar huecos entre temporadas', () => {
  const episode = (season, episode, watched = false) => ({ title: 'A', season, episode, watched })
  const parts = localParts([{ items: [episode(1, 1, true), episode(1, 3), episode(2, 4)] }], () => null)
  const first = partProgress(parts[0], 0, () => false)
  assert.equal(first.total, 3)
  assert.equal(first.single, 2)
  assert.equal(first.playable, false)
  assert.equal(partProgress(parts[1], 0, () => false).missing, 0)
  assert.equal(partProgress(parts[1], 0, () => true).single, 4)
})

test('Mapa de calor por día local, con año bisiesto, revisiones, versiones y series ocultas', () => {
  const stats = yearStats(
    [
      ['2023-12-31', 1, 60],
      ['2024-02-29', 1, 600],
      ['2024-02-29', 2, 120],
      ['2024-12-31', 1, 60],
      ['2024-10-01', 3, 60],
    ],
    2024,
    (id) => (id === 3 ? undefined : { id, title: 'A', episodeId: 1 }),
  )
  assert.equal(stats.cells.length, 366)
  assert.equal(stats.cells[59].n, 720)
  assert.equal(stats.episodes, 1)
  assert.equal(stats.days, 2)
  assert.equal(stats.seconds, 780)
  assert.equal(stats.top, 'A')
})

test('El temporizador gana a la cola, permite cancelar y no adelanta el apagado', { skip }, () => {
  run(`
    local C = require 'comfort'
    require 'episode'
    local sent = {}
    B.notify=function(key,value) sent[key]=value end
    local quit
    S.quit=function() quit=true end
    S.ready, S.position, S.duration, S.queue=true,1200,1200,{{id=7,label='Next'}}
    C.arm(true)
    observed['eof-reached']('',true)
    assert(values.pause and not S.timer and not S.open and not S.card and #S.queue==1 and not quit)
    C.action='shutdown'
    C.arm(false)
    S.queue={}
    observed['eof-reached']('',true)
    assert(S.timer and not S.card and not sent.power)
    S.timer.deadline=0
    C.tick()
    assert(S.card.kind=='power' and sent.countdown=='shutdown' and not sent.power)
    C.cancel()
    assert(sent.countdown=='')
    clock=90
    C.tick()
    assert(not sent.power and not quit)
    C.action='suspend'
    C.arm(true)
    C.fire()
    clock=119
    C.tick()
    assert(not sent.power)
    clock=120
    C.tick()
    assert(sent.power=='suspend')
    C.action='close'
    C.arm(true)
    C.fire()
    assert(quit and S.closeApp)
 `)
})

test(
  'El debanding distingue los tres niveles y restablece los parámetros al bajar la intensidad',
  { skip },
  () => {
    run(`
    local C=require 'comfort'
    local function check(level,threshold,radius,grain)
      C.deband(level)
      assert(values.deband and S.deband==level)
      assert(values['deband-iterations']==level)
      assert(values['deband-threshold']==threshold)
      assert(values['deband-range']==radius)
      assert(values['deband-grain']==grain)
    end
    check(3,192,10,16)
    check(2,112,12,12)
    check(1,48,16,8)
    C.deband(0)
    assert(not values.deband and S.deband==0)
    check(2,112,12,12)
    C.deband(99)
    assert(not values.deband and S.deband==0)
  `)
  },
)

test('Dos pistas independientes y modo noche reversible', { skip }, () => {
  run(`
    local C,T,A=require 'comfort',require 'tracks',require 'actions'
    mp.set_property=function(k,v) values[k]=v; return true end
    local file={type='sub',external=true,title='Anime - 03.es-419.full.ass'}
    assert(T.language(file)=='spa' and T.region(file)=='419')
    local sub={id=2,lang='jpn',type='sub',selected=true}
    values['track-list']={sub,{id=1,lang='spa',type='sub',selected=true}}
    values.sid='1'
    C.second(sub)
    assert(values['secondary-sid']=='2' and T.selected('sub').lang=='spa')
    local rows
    C.secondary({list=function(_,r) rows=r end},require 'widgets',T)
    rows[#rows-1].controls[1].fn()
    rows[#rows].controls[2].fn()
    assert(S.subPos==95 and S.secondPos==5)
    values['secondary-sid']='no'
    C.restore(T)
    assert(values['secondary-sid']=='2')
    A.pick(sub)
    assert(values['secondary-sid']=='no' and values.sid=='2')
    local commandv=mp.commandv
    mp.commandv=function(name,op,value)
      assert(name=='af' and (op=='remove' or value:find('acompressor')))
      return true
    end
    C.night(true)
    assert(S.night)
    C.night(false)
    assert(not S.night)
    mp.commandv=commandv
 `)
})

test(
  'Copiar con y sin subtítulos y guardar escena emplean la imagen elegida y la posición inicial',
  { skip },
  () => {
    run(`
    local A = require 'actions'
    local cmd,done,event
    B.notify=function(k,v) if k=='capture' then event=v end end
    mp.command_native_async=function(c,f) cmd,done=c,f end
    A.copy(true)
    assert(cmd[1]=='screenshot-to-file' and cmd[3]=='video')
    done(true)
    assert(event.target=='copy')
    messages['candy-captured']('copy')
    A.copy(false)
    assert(cmd[3]=='subtitles')
    done(true)
    messages['candy-captured']('copy')
    S.position=45
    A.favorite()
    S.position=50
    done(true)
    assert(event.at==45 and event.target=='scene')
 `)
  },
)
