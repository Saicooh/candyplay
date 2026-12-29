import { test } from 'node:test'
import assert from 'node:assert/strict'
import {
  playbackSpeed,
  readSettings,
  serializeSettings,
  speedAtPosition,
  speedPosition,
} from '../src/lib/settings.ts'
import { run, skip } from './lua.mjs'

test('La velocidad personalizada se guarda en centésimas y respeta los límites de mpv', () => {
  const settings = readSettings('{"speed":1.376}')
  assert.equal(settings.speed, 1.38)
  assert.equal(readSettings(serializeSettings(settings)).speed, 1.38)
  assert.equal(readSettings('{"speed":1.75}').speed, 1.75)
  assert.equal(readSettings('{"speed":0.25}').speed, 0.5)
  assert.equal(readSettings('{"speed":4}').speed, 2)
  assert.equal(readSettings('{"speed":null}').speed, 1)
  assert.equal(readSettings('{"speed":"2"}').speed, 1)
  assert.equal(playbackSpeed(0.5 - 0.05), 0.5)
  assert.equal(playbackSpeed(2 + 0.05), 2)
  assert.equal(playbackSpeed(1.1 + 0.05), 1.15)
})

test('La escala de Ajustes centra 1× y conserva cada centésima a ambos lados', () => {
  assert.deepEqual([0, 25, 50, 75, 100].map(speedAtPosition), [0.5, 0.75, 1, 1.5, 2])
  assert.equal(speedPosition(1), 50)
  for (let i = 50; i <= 200; i++) {
    assert.equal(speedAtPosition(speedPosition(i / 100)), i / 100)
  }
})

const panel = `
  local keys, press, release = {}
  mp.add_forced_key_binding = function(key, _, fn) keys[key] = fn end
  mp.set_key_bindings = function(bindings, name)
    if name == 'candy-panel' then release, press = bindings[1][2], bindings[1][3] end
  end
  mp.enable_key_bindings = function() end
  mp.set_mouse_area = function() end
  mp.get_osd_size = function() return 1280,720 end
  mp.create_osd_overlay = function() return {update=function() end, remove=function() end} end
  local commandv = mp.commandv
  mp.commandv = function(command)
    assert(command == 'quit', 'Unexpected command '..command)
    commandv(command)
  end
  local screen, panels, W, D = require 'screen', require 'panels', require 'widgets', require 'draw'
  require 'input'
  S.ready = true
  panels.open('speed')
  screen.draw()
  local function control(id)
    for _, b in ipairs(W.hits) do if b.id == 'panel:speed-'..id then return b end end
    error('Missing '..id)
  end
  local function check(rate)
    assert(S.speed == rate, 'expected '..rate..', got '..S.speed)
    assert(values.speed == rate and S.volume == 80 and not S.pause)
  end
`

test(
  'El deslizador de velocidad responde al arrastre y guarda el último valor al soltar',
  { skip },
  () => {
    run(
      panel +
        `
    local slider = control('slider')
    local function pointer(fraction)
      values['mouse-pos'] = {x=(slider.slide.x+fraction*slider.slide.w)*D.scale,
        y=(slider.y+slider.h/2)*D.scale, hover=true}
    end
    pointer(0.6)
    press()
    check(1.2)
    assert(S.drag and not S.toast and S.panel == 'speed')
    pointer(0.25)
    keys.mouse_move()
    screen.draw()
    check(0.75)
    pointer(0.5)
    keys.mouse_move()
    screen.draw()
    check(1)
    local centered = control('slider').slide
    assert(centered.thumb_x == centered.x+centered.w/2)
    pointer(-0.1)
    keys.mouse_move()
    screen.draw()
    check(0.5)
    pointer(1.1)
    keys.mouse_move()
    screen.draw()
    check(2)
    pointer(0.8)
    release()
    check(1.6)
    assert(not S.drag and B.read('status.json').speed == 1.6)
    keys.RIGHT()
    check(1.61)
    pointer(0.81)
    press()
    check(1.61)
    keys.ESC()
    assert(not S.drag and not S.panel)
  `,
    )
  },
)

test(
  'Con subtítulos a 640 × 360, los seis accesos caben en una fila bajo el deslizador',
  { skip },
  () => {
    run(`${panel}
    mp.get_osd_size = function() return 640,360 end
    values.sid = 1
    screen.draw()
    local count, row = 0, nil
    for _, b in ipairs(W.hits) do
      if b.id:match('^panel:rate') then
        assert(not row or b.y == row)
        count, row = count+1, b.y
      end
    end
    assert(count == 6 and W.caption_space > 0)
    assert(W.panel.y+W.panel.h <= D.h-90-W.caption_space)
    keys.RIGHT()
    keys.RIGHT()
    assert(S.focus == 'panel:rate2')
    keys.UP()
    assert(S.focus == 'panel:speed-slider')
    keys.RIGHT()
    check(1.01)
  `)
  },
)

test(
  'Las flechas afinan la velocidad sin pausar ni saltar y la rueda y los botones cambian 0,05×',
  { skip },
  () => {
    run(
      panel +
        `
    keys.TAB()
    assert(S.focus == 'panel:speed-slider')
    keys.RIGHT()
    check(1.01)
    keys.UP()
    check(1.02)
    keys.DOWN()
    keys.LEFT()
    check(1)
    keys.WHEEL_UP()
    check(1.05)
    control('more').fn()
    check(1.1)
    control('less').fn()
    keys.WHEEL_DOWN()
    check(1)
    keys.HOME()
    keys.LEFT()
    keys.WHEEL_DOWN()
    control('less').fn()
    check(0.5)
    keys.END()
    keys.RIGHT()
    keys.WHEEL_UP()
    control('more').fn()
    check(2)
    keys.ENTER()
    assert(not S.panel and B.read('status.json').speed == 2)
  `,
    )
  },
)

test('Tras arrastrar el deslizador, Espacio pausa y ESC no deja la barra fija', { skip }, () => {
  run(`${panel}
    local commands = {}
    local quit = mp.commandv
    mp.commandv = function(...)
      if (...) == 'quit' then return quit('quit') end
      commands[#commands+1] = table.concat({...}, ' ')
    end
    local function drag()
      local slider = control('slider')
      values['mouse-pos'] = {x=(slider.slide.x+0.4*slider.slide.w)*D.scale,
        y=(slider.y+slider.h/2)*D.scale, hover=true}
      press()
      release()
      screen.draw()
      check(0.9)
    end
    drag()
    keys.SPACE()
    assert(commands[1] == 'cycle pause' and S.panel == 'speed')
    keys.ESC()
    assert(not S.panel and not S.focus)
    panels.open('more')
    panels.submenu('speed')()
    screen.draw()
    drag()
    keys.ESC()
    assert(S.panel == 'more')
    keys.ESC()
    assert(not S.panel and not S.focus)
  `)
})

test('Los atajos de mpv se mantienen entre 0,5× y 2×', { skip }, () => {
  run(`
    S.ready = true
    values.speed = 0.25
    observed.speed('speed', values.speed)
    assert(S.speed == 0.5 and values.speed == 0.5)
    values.speed = 2.2
    observed.speed('speed', values.speed)
    assert(S.speed == 2 and values.speed == 2)
    S.save()
    assert(B.read('status.json').speed == 2)
    observed.speed('speed', 1.8)
    assert(S.speed == 1.8)
  `)
})

test('El deslizador no se sale con valores de mpv fuera de rango', { skip }, () => {
  run(`${panel}
    for _, speed in ipairs({8, 0.0625}) do
      S.speed = speed
      screen.draw()
      local slide = control('slider').slide
      assert(slide.thumb_x >= slide.x and slide.thumb_x <= slide.x+slide.w)
    end
  `)
})
