import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import './texts.mjs'
import { readSettings } from '../src/lib/settings.ts'
import { readTune, tuning } from '../src/lib/tuning.ts'
import { run, skip } from './lua.mjs'

const SHADERS = 'src-tauri/src/player/shaders/'
/** Lo que admite cada parámetro según su propio archivo. */
function parameters(file) {
  const text = readFileSync(SHADERS + file + '.glsl', 'utf8')
  const blocks = text.matchAll(/^\/\/!PARAM (\w+)\n([\s\S]*?)\n([^/\n][^\n]*)/gm)
  return Object.fromEntries(
    [...blocks].map(([, name, about]) => {
      const limit = (word) => Number(about.match(new RegExp(`//!${word} (.+)`))[1])
      return [name, { min: limit('MINIMUM'), max: limit('MAXIMUM'), live: /TYPE DYNAMIC/.test(about) }]
    }),
  )
}
/** Todas las combinaciones de las opciones de un escalador. */
function combinations(engine) {
  let all = [{}]
  for (const o of tuning[engine]) {
    const values = o.choices?.map(([v]) => v) ?? ('min' in o ? [o.min, o.value, o.max] : [true, false])
    all = all.flatMap((base) => values.map((v) => ({ ...base, [o.id]: v })))
  }
  return all
}

test('Lo guardado se completa con lo recomendado y se descarta lo que no vale', () => {
  const saved = {
    fsr: { sharpness: 40, limit: '16', denoise: 'no', retirada: 1 },
    nis: { sharpness: 900 },
    otro: { x: 1 },
  }
  const tune = readTune(saved)
  assert.deepEqual(Object.keys(tune), Object.keys(tuning))
  assert.deepEqual(tune.fsr, { ...readTune().fsr, sharpness: 40 })
  assert.equal(tune.nis.sharpness, 25)
  // Quien ya tenía Candyplay no ha guardado ninguna de estas opciones
  assert.deepEqual(readSettings('{"scale":"lines"}').tune, readTune())
  assert.equal(readSettings(JSON.stringify({ tune: saved })).tune.fsr.sharpness, 40)
  for (const options of Object.values(tuning))
    for (const o of options) if (o.choices) assert.ok(o.choices.some(([v]) => v === o.value))
})
test('Cada combinación de opciones usa archivos y parámetros que existen', { skip }, () => {
  const files = readdirSync(SHADERS).map((f) => f.replace('.glsl', ''))
  const cases = ['fsr', 'nis', 'sgsr', 'anime4k'].flatMap((engine) =>
    combinations(engine).map((values) => ({ engine, values })),
  )
  cases.push({ engine: 'lines', values: {} }, { engine: 'sharp', values: {} })
  const plans = run(
    `
    local models = require 'models'
    local plans = {}
    for i, c in ipairs(B.cfg.cases) do plans[i] = models.plan(c.engine, c.values) end
    B.write('result.json', plans)
  `,
    { opts: { cases } },
  )
  assert.equal(plans.length, cases.length)
  const known = Object.fromEntries(['FSR', 'NVScaler', 'SGSR'].map((f) => [f, parameters(f)]))
  const used = new Set()
  plans.forEach((plan, i) => {
    const names = plan.files.map((f) => f.match(/^\.\.\/shaders\/(.+)\.glsl$/)[1])
    names.forEach((n) => (assert.ok(files.includes(n), n), used.add(n)))
    assert.equal(new Set(names).size, names.length, 'Un archivo repetido en ' + plan.id)
    for (const [name, value] of Object.entries(plan.options)) {
      const [file, parameter] = name.split('/')
      const { min, max, live } = known[file][parameter]
      assert.ok(value >= min && value <= max, `${name}=${value}`)
      // Lo que obliga a compilar forma parte del nombre con el que se guarda
      assert.equal(plan.id.includes(`${parameter}=${value}`), !live, plan.id + ' ' + name)
    }
    assert.ok(plan.id.startsWith(cases[i].engine))
  })
  assert.deepEqual([...used].sort(), files.sort(), 'Sobran archivos')
  // Los equipos que ya prepararon ArtCNN no tienen que repetirlo
  assert.deepEqual(
    plans.slice(-2).map((p) => p.id),
    ['lines', 'sharp'],
  )
})
test('Un escalador se aplica cuando está preparado y la nitidez cambia al momento', { skip }, () => {
  run(`
    local models = require 'models'
    local ready = {}
    models.ready = function(plan) return ready[plan.id] == true end
    models.mark = function(plan) ready[plan.id] = true end
    values.height, values.width = 480, 854
    local scaler = require 'scaler'
    local tune = require 'tune'
    assert(scaler.active() == 'off' and #opened == 0)
    scaler.set('fsr')
    assert(#opened == 1 and scaler.preparing() and not values['glsl-shaders'], 'Se ha aplicado sin preparar')
    -- La nitidez no obliga a preparar otra vez y se aplica la última
    tune.set('fsr', 'sharpness', 50); scaler.retune()
    assert(#opened == 1)
    opened[1].done(true, {status=0})
    assert(scaler.active() == 'fsr' and values['glsl-shaders'][1]:find('FSR.glsl', 1, true))
    assert(values['glsl-shader-opts']['FSR/Sharpness'] == '1.000')
    tune.set('fsr', 'sharpness', 100); scaler.retune()
    assert(#opened == 1 and values['glsl-shader-opts']['FSR/Sharpness'] == '0.000')
    -- Lo que se compila espera a que se deje de cambiar y no quita lo que ya se ve
    for _, v in ipairs({'3', '4', '8'}) do tune.set('fsr', 'limit', v); scaler.retune() end
    assert(#opened == 1)
    expire(0.5)
    assert(#opened == 2 and values['glsl-shader-opts']['FSR/easuMaxScale'] == '2')
    -- Si mientras se prepara se elige otro, lo preparado no se aplica
    scaler.set('nis')
    assert(#opened == 3)
    opened[2].done(true, {status=0})
    assert(values['glsl-shaders'][1]:find('FSR.glsl', 1, true) and values['glsl-shader-opts']['FSR/easuMaxScale'] == '2')
    opened[3].done(true, {status=0})
    assert(scaler.active() == 'nis' and values['glsl-shader-opts']['NVScaler/Sharpness'] == '0.250')
    -- Al volver ya está preparado
    scaler.set('fsr')
    assert(#opened == 3 and values['glsl-shader-opts']['FSR/easuMaxScale'] == '8')
    -- Lo de Ajustes también lo está
    tune.reset('fsr'); scaler.retune(); expire(0.5)
    assert(#opened == 3 and values['glsl-shader-opts']['FSR/easuMaxScale'] == '2' and not S.choice.tune)
    tune.set('fsr', 'flat', true); scaler.retune(); expire(0.5)
    assert(#opened == 4)
    opened[4].done(false)
    assert(scaler.wanted == 'off' and scaler.problem:find('FSR', 1, true))
    -- La comprobación de lo que se veía antes ya no tiene nada que mirar
    expire(3)
  `)
})
test('Anime4K también actúa sin ampliar y los demás no', { skip }, () => {
  run(`
    local models = require 'models'
    models.ready = function() return true end
    local tune = require 'tune'
    local scaler = require 'scaler'
    for _, mode in ipairs(scaler.ORDER) do
      scaler.set(mode)
      assert(scaler.useful() == (mode == 'anime4k'), mode)
      assert(scaler.active() == (mode == 'anime4k' and mode or 'off'), mode)
    end
    -- Salvo en el modo C, que solo tiene redes que amplían
    tune.set('anime4k', 'mode', 'C'); scaler.set('anime4k')
    assert(not scaler.useful() and scaler.active() == 'off')
    tune.reset('anime4k')
    values.width, values.height = 1280, 720
    for _, mode in ipairs(scaler.ORDER) do
      scaler.set(mode)
      assert(scaler.active() == mode, mode)
      -- Se comprueba que se ejecuta y que llega a tiempo
      if mode ~= 'off' then
        values['vo-passes'] = {fresh={{desc=models.plan(mode, tune.values(mode)).mark..' x', avg=1e6}}}
        expire(3)
        assert(scaler.wanted == mode)
      end
    end
    values['vo-passes'] = {fresh={{desc='Otra cosa', avg=1e6}}}
    scaler.set('sgsr'); expire(3)
    assert(scaler.wanted == 'off' and S.toast.text:find('no puede usar SGSR', 1, true))
    values['vo-passes'] = {fresh={{desc='Anime4K', avg=35e6}}}
    scaler.set('anime4k'); expire(3)
    assert(scaler.wanted == 'off' and S.toast.text:find('no llega a tiempo', 1, true))
  `)
})
test('Un escalador demasiado lento se puede recuperar con otras opciones', { skip }, () => {
  run(`
    local models = require 'models'
    local ready = {}
    models.ready = function(plan) return ready[plan.id] == true end
    models.mark = function(plan) ready[plan.id] = true end
    values.width, values.height = 854, 480
    local tune = require 'tune'
    local scaler = require 'scaler'
    local function slow(on) values['vo-passes'] = {fresh={{desc='Anime4K', avg=on and 35e6 or 1e6}}} end
    slow(true)
    tune.set('anime4k', 'size', 'UL')
    scaler.set('anime4k')
    opened[1].done(true, {status=0})
    assert(scaler.active() == 'anime4k' and scaler.tuned() == 'anime4k')
    expire(3)
    assert(scaler.wanted == 'off' and scaler.active() == 'off' and scaler.tuned() == 'anime4k')
    -- Bajar el tamaño lo vuelve a elegir
    slow(false)
    tune.set('anime4k', 'size', 'M'); scaler.retune(); expire(0.5)
    assert(scaler.wanted == 'anime4k' and scaler.tuned() == 'anime4k' and not scaler.problem)
    opened[2].done(true, {status=0})
    expire(3)
    assert(scaler.active() == 'anime4k')
    -- Lo que va lento no descarta lo que se eligió después y aún se prepara
    slow(true)
    tune.set('anime4k', 'size', 'UL'); scaler.retune(); expire(0.5)
    scaler.set('fsr')
    assert(#opened == 3 and scaler.active() == 'anime4k')
    expire(3)
    assert(scaler.wanted == 'fsr' and scaler.active() == 'off' and not scaler.problem)
    opened[3].done(true, {status=0})
    assert(scaler.active() == 'fsr')
    -- Elegir Normal olvida lo descartado
    scaler.set('off')
    assert(scaler.tuned() == 'off')
  `)
})
