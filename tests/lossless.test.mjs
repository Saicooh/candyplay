import { test } from 'node:test'
import assert from 'node:assert/strict'
import { cpSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { tmpdir } from 'node:os'
import { spawnSync } from 'node:child_process'
import { defaults } from '../src/lib/settings.ts'

const mpv = resolve('.tools/mpv/mpv.exe')
/** Ejecuta un guion con los módulos del reproductor, sin vídeo y con las propiedades de mpv simuladas. */
function run(script, lossless = true) {
  const dir = mkdtempSync(join(tmpdir(), 'candyplay-lossless-'))
  try {
    cpSync(resolve('src-tauri/src/player/lua'), join(dir, 'candy'), { recursive: true })
    writeFileSync(join(dir, 'candy', 'main.lua'), fake + script + "\nmp.commandv('quit')")
    const opts = { ...defaults, queue: [], episodes: [] }
    writeFileSync(join(dir, 'session.json'), JSON.stringify({ title: '', label: '', opts, lossless }))
    const args = ['--no-config', '--no-terminal', '--no-osc', '--vo=null', '--ao=null', '--idle=yes']
    const proc = spawnSync(
      mpv,
      [...args, '--force-window=no', '--load-scripts=no', '--log-file=run.log', '--script=candy'],
      { cwd: dir, windowsHide: true, timeout: 4500 },
    )
    const log = readFileSync(join(dir, 'run.log'), 'utf8').split('\n')
    const errors = log.filter((l) => /\[e\]\[candy\]/.test(l)).join('\n')
    assert.equal(proc.status, 0, errors)
    assert.equal(errors, '')
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
}
const fake = `
  local values = {['display-fps']=240, ['container-fps']=23.976, ['video-params/gamma']='bt.1886',
    ['display-sync-active']=true, ['lsfg-enable']=false, ['lsfg-version']='4', width=1920, height=1080,
    ['osd-dimensions']={w=1920, h=1080}}
  local sets, clock, tick = 0, 0, nil
  mp.get_time = function() return clock end
  local function get(name, default) if values[name] == nil then return default end return values[name] end
  mp.get_property, mp.get_property_number, mp.get_property_bool, mp.get_property_native = get, get, get, get
  local function set(name, value) values[name] = value; sets = sets+1 end
  mp.set_property, mp.set_property_number, mp.set_property_bool = set, set, set
  local observed = {}
  mp.observe_property = function(name, _, fn) observed[name] = fn end
  mp.add_timeout = function() return {kill=function() end} end
  mp.add_periodic_timer = function(every, fn) if every == 0.25 then tick = fn end end
  local S = require 'state'
  -- Pasan dos segundos en los que se presentan tantas imágenes, y otras tantas no salen de LSFG
  local stats = {total=0, fallback=0, unique_generated=0, unique_original=0}
  local function pass(shown, fallback)
    clock = clock+2
    stats = {total=stats.total+shown, fallback=stats.fallback+fallback,
      unique_generated=stats.unique_generated+shown-fallback, unique_original=0}
    values['lsfg-stats'] = stats
    tick()
  end
`
const skip = !existsSync(mpv) || process.platform !== 'win32'

test('Lossless Scaling solo se activa con vídeos que puede mejorar', { skip }, () => {
  run(`
    local lossless = require 'lossless'
    local function active() lossless.use(false); lossless.use(true); return lossless.on() end
    assert(active() and values['lsfg-multiplier'] == 'display' and values['lsfg-flow-scale'] == 1)
    values.height = 480
    assert(active() and math.abs(values['lsfg-flow-scale']-480/1080) < 0.001)
    values['video-params/gamma'] = 'pq'
    assert(not active(), 'HDR no está admitido')
    values['video-params/gamma'] = 'bt.1886'
    values['display-fps'] = 60
    assert(active())
    S.speed = 2
    assert(not active(), 'A 48 fps no caben imágenes nuevas en 60 Hz')
    S.speed = 1
    -- Un archivo sin frecuencia espera a que mpv la mida
    values['container-fps'] = nil
    assert(not active())
    values['estimated-vf-fps'] = 23.97
    tick()
    assert(lossless.on())
    lossless.use(false)
    tick()
    assert(not lossless.on(), 'Original no se vuelve a activar solo')
  `)
})
test('Si la tarjeta gráfica no llega se reduce el trabajo antes de renunciar', { skip }, () => {
  run(`
    local lossless = require 'lossless'
    lossless.use(true)
    for i = 1, 5 do pass(480, 0) end
    assert(values['lsfg-multiplier'] == 'display' and math.abs(lossless.rate-240) < 1)
    -- Un tirón suelto no cuenta
    pass(300, 0); pass(480, 0); pass(300, 0)
    assert(values['lsfg-multiplier'] == 'display')
    pass(300, 0)
    assert(lossless.on() and values['lsfg-multiplier'] == '2' and values['lsfg-flow-scale'] == 0.5)
    for i = 1, 3 do pass(300, 0) end
    assert(not lossless.on() and S.toast.text:find('no llega a tiempo', 1, true))
    lossless.use(false); lossless.use(true)
    assert(not lossless.on(), 'No se vuelve a intentar en este episodio')
    -- Otra pantalla puede pedir menos imágenes
    observed['display-fps']()
    lossless.use(true)
    assert(lossless.on() and values['lsfg-multiplier'] == 'display')
  `)
})
test('Una pausa, un corte de red o un plano fijo no cuentan como retraso', { skip }, () => {
  run(`
    local lossless = require 'lossless'
    lossless.use(true)
    pass(480, 0)
    for i = 1, 6 do
      -- La reproducción se para y sigue entre dos comprobaciones
      observed['core-idle']()
      pass(120, 0)
      pass(300, 0)
    end
    for _, name in ipairs({'core-idle', 'display-sync-active'}) do
      local usual = values[name]
      for i = 1, 6 do
        values[name] = name == 'core-idle'
        pass(1, 1)
        values[name] = usual
        pass(300, 0)
        pass(300, 0)
      end
    end
    assert(lossless.on() and values['lsfg-multiplier'] == 'display' and values['lsfg-version'] == '4')
    pass(300, 0)
    assert(values['lsfg-multiplier'] == '2', 'El retraso continuo sí cuenta')
  `)
})
test('Un fallo de LSFG prueba la versión 3.1 y después deja la interpolación de mpv', { skip }, () => {
  run(`
    local lossless = require 'lossless'
    lossless.use(true)
    pass(480, 480); pass(480, 480)
    assert(lossless.on() and values['lsfg-version'] == '3.1')
    pass(480, 480); pass(480, 480)
    assert(not lossless.on() and S.toast.text:find('no funciona con este vídeo', 1, true))
    observed['display-fps']()
    lossless.use(true)
    assert(not lossless.on(), 'Otra pantalla no arregla la DLL')
  `)
})
test('El mpv normal no recibe ninguna opción de LSFG', { skip }, () => {
  run(
    `
    local lossless = require 'lossless'
    lossless.use(true)
    assert(sets == 0 and tick == nil and not lossless.on())
  `,
    false,
  )
})
