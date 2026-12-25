import { test } from 'node:test'
import { defaults } from '../src/lib/settings.ts'
import { run as start, skip } from './lua.mjs'

const run = (script, options) =>
  start(
    `
  -- Pasan dos segundos en los que se presentan tantas imágenes, y otras tantas no salen de LSFG
  local stats = {total=0, fallback=0, unique_generated=0, unique_original=0}
  local function pass(shown, fallback)
    clock = clock+2
    stats = {total=stats.total+shown, fallback=stats.fallback+fallback,
      unique_generated=stats.unique_generated+shown-fallback, unique_original=0}
    values['lsfg-stats'] = stats
    tick()
  end
` + script,
    options,
  )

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
test('Se puede elegir el modelo, las imágenes y el análisis del movimiento', { skip }, () => {
  const chosen = { model: 'light', frames: '3', flow: '75' }
  run(
    `
    local lossless = require 'lossless'
    local tune = require 'tune'
    lossless.use(true)
    assert(values['lsfg-version'] == '3.1' and values['lsfg-performance-mode'] == 'performance')
    assert(values['lsfg-multiplier'] == '3' and values['lsfg-flow-scale'] == 0.75)
    assert(lossless.model() == 'LSFG 3.1 ligero')
    -- Si no llega, también se reduce lo elegido
    pass(480, 0); pass(300, 0); pass(300, 0)
    assert(values['lsfg-multiplier'] == '2' and values['lsfg-flow-scale'] == 0.375)
    -- Cambiar de modelo durante el vídeo empieza de nuevo y se recuerda
    tune.set('lsfg', 'model', '4')
    lossless.retune()
    assert(values['lsfg-version'] == '4' and values['lsfg-performance-mode'] == 'quality')
    assert(values['lsfg-multiplier'] == '3' and S.choice.tune.lsfg.model == '4' and S.changed)
    assert(lossless.model() == 'LSFG 4')
    -- Una DLL antigua no trae el 4 y mpv usa el 3.1
    values['lsfg-stats'] = {version='3.1'}
    assert(lossless.model() == 'LSFG 3.1')
    values['lsfg-stats'] = nil
    tune.reset('lsfg')
    lossless.retune()
    assert(not S.choice.tune and lossless.model() == 'LSFG 3.1 ligero')
  `,
    { opts: { tune: { ...defaults.tune, lsfg: chosen } } },
  )
})
test('El modelo elegido a mano no se cambia por otro si falla', { skip }, () => {
  run(`
    local lossless = require 'lossless'
    local tune = require 'tune'
    tune.set('lsfg', 'model', '3.1')
    lossless.use(true)
    pass(480, 480); pass(480, 480)
    assert(not lossless.on(), 'No hay una versión anterior que probar')
    tune.set('lsfg', 'model', '4')
    lossless.retune()
    assert(lossless.on() and values['lsfg-version'] == '4', 'Elegir otro modelo lo intenta otra vez')
    pass(480, 480); pass(480, 480)
    assert(lossless.on() and values['lsfg-version'] == '3.1' and lossless.model() == 'LSFG 3.1')
  `)
})
test('El mpv normal no recibe ninguna opción de LSFG', { skip }, () => {
  run(
    `
    local lossless = require 'lossless'
    lossless.use(true)
    assert(sets == 0 and tick == nil and not lossless.on())
  `,
    { lossless: false },
  )
})
