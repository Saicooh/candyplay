import { test } from 'node:test'
import assert from 'node:assert/strict'
import { playbackSpeed, readSettings, serializeSettings } from '../src/lib/settings.ts'
import { run, skip } from './lua.mjs'

test('La velocidad personalizada se guarda en centésimas y respeta los límites de mpv', () => {
  const settings = readSettings('{"speed":1.376}')
  assert.equal(settings.speed, 1.38)
  assert.equal(readSettings(serializeSettings(settings)).speed, 1.38)
  assert.equal(readSettings('{"speed":1.75}').speed, 1.75)
  assert.equal(readSettings('{"speed":null}').speed, 1)
  assert.equal(readSettings('{"speed":"2"}').speed, 1)
  assert.equal(playbackSpeed(0.25 - 0.05), 0.25)
  assert.equal(playbackSpeed(4 + 0.05), 4)
  assert.equal(playbackSpeed(1.1 + 0.05), 1.15)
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
    pointer(0.3)
    press()
    check(1.38)
    assert(S.drag and not S.toast and S.panel == 'speed')
    pointer(-0.1)
    keys.mouse_move()
    screen.draw()
    check(0.25)
    pointer(1.1)
    keys.mouse_move()
    screen.draw()
    check(4)
    pointer(0.4)
    release()
    check(1.75)
    assert(not S.drag and B.read('status.json').speed == 1.75)
    keys.RIGHT()
    check(1.76)
    pointer(0.41)
    press()
    check(1.76)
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
    check(0.25)
    keys.END()
    keys.RIGHT()
    check(4)
    keys.ENTER()
    assert(not S.panel and B.read('status.json').speed == 4)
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
      check(1.75)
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

test('El deslizador no se sale si las teclas de mpv superan sus límites', { skip }, () => {
  run(`${panel}
    for _, speed in ipairs({8, 0.0625}) do
      S.speed = speed
      screen.draw()
      local slide = control('slider').slide
      assert(slide.thumb_x >= slide.x and slide.thumb_x <= slide.x+slide.w)
    end
  `)
})
