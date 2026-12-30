import { test } from 'node:test'
import assert from 'node:assert/strict'
import { existsSync, mkdtempSync, writeFileSync, readFileSync, rmSync, cpSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { tmpdir } from 'node:os'
import { spawnSync } from 'node:child_process'
import { locales } from './texts.mjs'
import { defaults, skins } from '../src/lib/settings.ts'
import { tuning } from '../src/lib/tuning.ts'
import { run, skip } from './lua.mjs'
const mpv = resolve('.tools/mpv/mpv.exe')

test('El tiempo de reproducción excluye pausas, saltos y esperas de red', { skip }, () => {
  run(`
    require 'timeline'
    local elapsed
    B.write = function(_, data) elapsed = data.elapsed end
    S.ready, S.live = true, true
    S.save()
    clock = 2
    observed.pause(nil, true)
    assert(elapsed == 2)
    clock = 10
    observed.pause(nil, false)
    clock = 11
    observed.seeking(nil, true)
    S.moved(800)
    clock = 15
    observed.seeking(nil, false)
    clock = 16
    observed['paused-for-cache'](nil, true)
    clock = 22
    observed['paused-for-cache'](nil, false)
    clock = 23
    S.save()
    assert(elapsed == 5)
  `)
})
test('Guardar un fotograma espera la confirmación de mpv sin bloquear los controles', { skip }, () => {
  run(`
    local actions = require 'actions'
    local shots, complete = 0
    mp.command_native_async = function(args, done)
      assert(args[1] == 'screenshot' and args[2] == 'subtitles')
      shots, complete = shots+1, done
    end
    S.last = -math.huge
    actions.capture()
    assert(shots == 1 and not S.toast and values['screenshot-sw'])
    actions.volume(-5)
    assert(S.volume == 75)
    actions.capture()
    assert(shots == 1 and S.toast.text == B.t('shot.saving'))
    complete(true)
    assert(S.toast.text == B.t('shot.saved') and S.last == -math.huge and not S.pause)
    S.pause = true
    for _, gamma in ipairs({'pq', 'hlg'}) do
      values['video-params/gamma'] = gamma
      actions.capture()
      assert(values['screenshot-sw'] == false)
      complete(false)
      assert(S.toast.text == B.t('shot.failed') and S.pause)
    end
    assert(shots == 3)
  `)
})
test('El desvanecido termina a los dos segundos y respeta el movimiento reducido', { skip }, () => {
  run(`
    mp.get_osd_size = function() return 1280, 720 end
    mp.set_mouse_area = function() end
    mp.create_osd_overlay = function() return {update=function() end, remove=function() end} end
    local screen, bar, D = require 'screen', require 'bar', require 'draw'
    local opacity
    bar.draw = function() opacity = D.opacity end
    S.ready = true
    S.wake()
    clock = 1.75
    screen.draw()
    assert(opacity == 1)
    clock = 1.88
    screen.draw()
    assert(math.abs(opacity-0.5) < 1e-6)
    B.cfg.reducedMotion = true
    screen.draw()
    assert(opacity == 1)
    clock = 2
    screen.draw()
    assert(not screen.visible and values['cursor-autohide'] == 'always')
  `)
})
test('El icono y el texto de salto quedan centrados juntos al cambiar de etiqueta', { skip }, () => {
  run(`
    local D, W, G = require 'draw', require 'widgets', require('theme').G
    local widths = {['Saltar opening']=84, ['Saltar ending']=77}
    local left, right, measured = nil, nil, 0
    D.text_width = function(text, size)
      measured = measured+1
      return widths[text]*size/16
    end
    D.glyph = function(x, _, _, size, _, align) left = align == 4 and x or x-size/2 end
    D.label = function(x, _, text, _, _, align) right = x+widths[text]*(align == 4 and 1 or 0.5) end
    for _, text in ipairs({'Saltar opening', 'Saltar opening', 'Saltar ending'}) do
      W.button('bar:intro', 30, 50, 176, 38, text, nil, {icon=G.next, size=16, width=160})
      assert(left-30 == 206-right)
    end
    assert(measured == 2)
  `)
})
test('El botón de salto se resalta sin repetir su etiqueta en una ayuda', { skip }, () => {
  run(`
    mp.get_osd_size = function() return 1280, 720 end
    mp.set_mouse_area = function() end
    mp.create_osd_overlay = function() return {update=function() end, remove=function() end} end
    local screen, W, D, T = require 'screen', require 'widgets', require 'draw', require 'theme'
    local mouse = {hover=true, x=640, y=360}
    values['mouse-pos'] = mouse
    S.ready, S.duration = true, 300
    observed['chapter-list']('chapter-list', {{title='OP',time=0},{title='ED',time=200}})
    local button, fill, ink, labels
    D.rounded = function(x, y, _, _, _, color)
      if button and x == button.x and y == button.y then fill = color end
    end
    D.label = function(_, _, text, _, color)
      if button and text == button.name then ink, labels = color, labels+1 end
    end
    local function check(highlight)
      fill, ink, labels = nil, nil, 0
      screen.draw()
      assert(labels == 1, 'La etiqueta del salto debe aparecer una sola vez')
      assert(fill == (highlight and T.over.accent or '1B1B21'))
      assert(ink == (highlight and T.over.on or T.over.fg))
    end
    for _, pos in ipairs({10, 210}) do
      S.position, button = pos, nil
      screen.draw()
      for _, b in ipairs(W.hits) do if b.id == 'bar:intro' then button = b end end
      mouse.x, mouse.y = button.x+button.w/2, button.y+button.h/2
      check(true)
      clock = clock+0.6
      check(true)
      mouse.x = button.x-1
      check(false)
      S.focus = button.id
      check(true)
      S.focus = nil
    end
  `)
})
test('Los saltos duran seis segundos y siguen activos con el cursor encima', { skip }, () => {
  run(`
    local idle, panel_width, panel_y, jump, shortcut
    mp.register_idle = function(fn) idle = fn end
    mp.get_osd_size = function() return 1280, 720 end
    mp.set_mouse_area = function(x, y, right, _, name)
      if name == 'candy-panel' then panel_width, panel_y = right-x, y end
    end
    mp.create_osd_overlay = function() return {update=function() end, remove=function() end} end
    mp.add_forced_key_binding = function(_, name, fn) if name=='candy-intro' then shortcut=fn end end
    mp.set_key_bindings = function() end
    mp.enable_key_bindings = function() end
    local screen, W, D = require 'screen', require 'widgets', require 'draw'
    require 'input'
    local button, opacity = W.button
    W.button = function(id, ...)
      if id == 'bar:intro' then opacity = D.opacity end
      return button(id, ...)
    end
    local function shown(id)
      for _, b in ipairs(W.hits) do if b.id == id then return b end end
    end
    local function draw(at)
      clock, opacity = at, nil
      screen.draw()
      assert(D.opacity == 1)
      local skip = shown('bar:intro')
      if skip then assert(skip.y == panel_y and skip.w == panel_width) end
      return skip
    end
    S.ready, S.duration, S.last = true, 1400, -math.huge
    local chapters = {{title='OP',time=10},{title='Part A',time=100},
      {title='ED',time=1200},{title='After',time=1290},{title='Preview',time=1380}}
    observed['chapter-list']('chapter-list', chapters)
    S.position = 25
    local opening = draw(0)
    assert(opening.name == 'Saltar opening' and not screen.visible and opacity == 1)
    S.wake()
    assert(draw(1).y == opening.y and screen.visible)
    S.position = 35
    assert(draw(5.5).y == opening.y and not screen.visible and opacity == 1)
    idle()
    assert(math.abs(timers[#timers].after-0.1) < 1e-6)
    assert(draw(5.8) and math.abs(opacity-0.5)<1e-6 and not screen.visible)
    assert(not draw(6) and panel_width==0)
    S.wake()
    observed['chapter-list']('chapter-list', chapters)
    assert(not draw(7) and screen.visible)
    local command = mp.commandv
    mp.commandv = function(cmd, ...) if cmd=='seek' then jump=... else command(cmd, ...) end end
    shortcut()
    assert(jump==100 and shown('bar:undo'))
    S.position = 100
    draw(14)
    assert(shown('bar:undo'))
    draw(15.1)
    assert(not shown('bar:undo'))
    S.position = 1201
    local ending = draw(16)
    assert(ending.name == 'Saltar ending' and ending.y == opening.y and not screen.visible)
    S.wake()
    assert(draw(17).y == ending.y and screen.visible)
    S.last = -math.huge
    assert(draw(20).y == ending.y and not screen.visible)
    S.wake()
    assert(draw(21.8) and screen.visible and math.abs(opacity-0.5)<1e-6)
    assert(not draw(22) and screen.visible)
    S.position = 1190
    assert(not draw(23))
    S.position, B.cfg.reducedMotion = 1202, true
    assert(draw(24) and draw(29.9) and opacity == 1)
    assert(not draw(30))
    S.position = 1381
    assert(draw(31) and draw(38))

    -- Enter during the fade, then keep the pointer still past the original deadline.
    local mouse = {hover=true, x=opening.x+opening.w/2, y=opening.y+opening.h/2}
    S.position, B.cfg.reducedMotion = 25, false
    assert(draw(40) and draw(45.8) and opacity < 1)
    values['mouse-pos'], screen.moved = mouse, true
    assert(draw(45.9) and opacity == 1)
    assert(draw(53) and opacity == 1 and panel_width == opening.w)
    mouse.x = opening.x-1
    assert(draw(54) and draw(54.2) and math.abs(opacity-0.5)<1e-6)
    assert(not draw(54.5) and panel_width == 0)
    mouse.x = opening.x+5
    assert(not draw(55), 'Pasar por donde estaba el botón no debe recuperarlo')

    S.position, B.cfg.reducedMotion, S.pause = 1201, true, true
    assert(draw(56) and draw(64) and opacity == 1 and not screen.visible)
    assert(values['cursor-autohide'] == 'no')
    mouse.hover = false
    assert(not draw(65) and panel_width == 0)
    mouse.hover, S.position = true, 25
    assert(draw(66) and draw(74))
    S.position = 100
    assert(not draw(75) and panel_width == 0)

    S.position, jump = 1201, nil
    assert(draw(76))
    assert(draw(84).fn() and jump == 1290)
    mp.commandv = command
    assert(not draw(85) and shown('bar:undo'))
  `, { opts: { thumbs: 'off', hide: 3, reducedMotion: false } })
})
test('Escalado anima la rueda y el teclado sin mover el título ni el pie', { skip }, () => {
  run(`
    local keys, press, release, picked = {}
    local w, h = 1280, 720
    mp.get_osd_size = function() return w, h end
    mp.register_idle = function() end
    mp.set_mouse_area = function() end
    mp.create_osd_overlay = function() return {update=function() end, remove=function() end} end
    mp.add_forced_key_binding = function(k, _, fn) keys[k] = fn end
    mp.set_key_bindings = function(bindings, name)
      if name=='candy-panel' then release, press = bindings[1][2], bindings[1][3] end
    end
    mp.enable_key_bindings = function() end
    local screen, panels = require 'screen', require 'panels'
    local W, D, scaler = require 'widgets', require 'draw', require 'scaler'
    require 'input'
    local function hit(id)
      for _, b in ipairs(W.hits) do if b.id=='panel:'..id then return b end end
    end
    local function position(at)
      clock = at
      screen.draw()
      return hit('scale-off').y
    end
    S.ready, S.pause, S.duration = true, true, 1200
    scaler.wanted = 'anime4k'
    scaler.set = function(mode) picked=mode end
    panels.open('scale')
    local start = position(1)
    local footer, close = hit('remember').y, hit('close').y
    assert(hit('tune').w==0)
    keys.WHEEL_DOWN()
    assert(S.dirty and hit('scale-off').y==start)
    local mid = position(1.04)
    assert(mid<start and mid>start-30 and S.dirty)
    assert(hit('remember').y==footer and hit('close').y==close)
    assert(hit('tune').h>0 and hit('tune').h<40)
    assert(hit('tune').y+hit('tune').h<footer and not D.clip)
    values['mouse-pos'] = {hover=true,x=hit('scale-off').x+30,y=mid+4}
    press()
    assert(picked=='off')
    keys.WHEEL_UP()
    assert(math.abs(hit('scale-off').y-mid)<0.01)
    assert(position(1.08)>mid and position(1.26)==start and not S.dirty)
    S.focus = 'panel:scale-anime4k'
    keys.DOWN()
    assert(S.focus=='panel:tune' and S.scroll==1 and S.dirty)
    assert(position(1.31)<start and position(1.5)==start-30 and not S.dirty)
    assert(hit('remember').y==footer and hit('tune').h==40)
    keys.WHEEL_UP()
    position(1.54)
    panels.close()
    panels.open('scale')
    assert(position(2)==start and not S.dirty)
    local slider = hit('scroll')
    local mouse = values['mouse-pos']
    mouse.x, mouse.y = slider.x+4, slider.y+10
    press()
    mouse.y = mouse.y+slider.slide.h/2
    keys.mouse_move()
    assert(math.abs(position(2.02)-(start-15))<0.01)
    assert(S.drag and not S.dirty)
    mouse.y = slider.y+slider.h
    release()
    assert(position(2.25)==start-30 and not S.drag)
    keys.WHEEL_UP()
    assert(position(2.5)==start)
    w,h = 960,540
    local top = position(3)
    keys.WHEEL_DOWN()
    local first = position(3.03)
    keys.WHEEL_DOWN()
    assert(S.scroll==2 and position(3.06)<first and position(3.23)==top-60)
    B.cfg.reducedMotion=true
    keys.WHEEL_UP()
    assert(hit('scale-off').y==top-30 and not S.dirty)
  `, { opts: { thumbs: 'off', reducedMotion: false } })
})
test('En una ventana pequeña se puede leer, cambiar de pista y arrastrar la lista', { skip }, () => {
  run(`
    local press, release
    mp.register_idle = function() end
    mp.get_osd_size = function() return 680, 460 end
    mp.set_mouse_area = function() end
    mp.create_osd_overlay = function() return {update=function() end, remove=function() end} end
    mp.add_forced_key_binding = function() end
    mp.set_key_bindings = function(bindings, name)
      if name=='candy-panel' then release, press = bindings[1][2], bindings[1][3] end
    end
    mp.enable_key_bindings = function() end
    local screen, panels = require 'screen', require 'panels'
    local W, D = require 'widgets', require 'draw'
    require 'input'
    local mouse = {hover=true,x=0,y=0}
    values['mouse-pos'], values.sid = mouse, '1'
    values['track-list'] = {
      {id=1,type='audio',lang='jpn',selected=true}, {id=2,type='audio',lang='spa'},
      {id=1,type='sub',lang='spa',selected=true}, {id=2,type='sub',lang='eng'}
    }
    local function shown(id)
      for _,b in ipairs(W.hits) do if b.id==id and b.w>0 then return b end end
    end
    S.ready, S.duration = true, 1200
    screen.draw()
    local lifted = values['sub-pos']
    panels.open('tracks')
    screen.draw()
    assert(shown('panel:s1') and shown('panel:remember'))
    assert(values['sub-pos']>lifted and values['sub-pos']<100)
    assert(W.panel.y+W.panel.h < D.h-180)
    shown('panel:a2').fn()
    assert(values.aid=='2')
    local scroll = shown('panel:scroll')
    mouse.x, mouse.y = (scroll.x+5)*D.scale, (scroll.y+4)*D.scale
    press()
    assert(S.drag and S.drag.id=='panel:scroll')
    mouse.y = (scroll.y+scroll.h)*D.scale
    release()
    screen.draw()
    assert(S.scroll>0 and shown('panel:sync:more') and not S.drag)
    panels.close()
    screen.draw()
    assert(values['sub-pos']==lifted)
    S.last = -math.huge
    screen.draw()
    assert(values['sub-pos']==100)
  `, { opts: { thumbs: 'off', reducedMotion: true } })
})
test('Un subtítulo activo sin idioma no provoca un aviso falso', { skip }, () => {
  run(`
    local loaded
    mp.register_idle = function() end
    mp.set_mouse_area = function() end
    mp.register_event = function(name, fn) if name=='file-loaded' then loaded=fn end end
    require 'player'
    local sub = {type='sub',id=1,selected=true,external=true,title='01.ass'}
    values['track-list'] = {sub}
    loaded()
    assert(not S.toast)
    S.ready, sub.lang = false, 'eng'
    loaded()
    assert(S.toast and S.toast.text:find('español') and S.toast.text:find('Pulsa S'))
    S.ready, B.cfg.keys.tracks = false, ''
    loaded()
    assert(S.toast.text == B.t('start.chooseSubtitles'))
  `, { opts: { subs: 'spa', thumbs: 'off' } })
})
test('Los controles siguen a la pantalla y dejan de repetir fotogramas al ocultarse', { skip }, () => {
  run(`
    local idle, move, updates = nil, nil, 0
    mp.register_idle = function(fn) idle = fn end
    mp.get_osd_size = function() return 1280, 720 end
    mp.set_mouse_area = function() end
    mp.create_osd_overlay = function()
      -- Measuring a label on a hidden overlay does not present a frame.
      return {update=function(self) if not self.hidden then updates=updates+1 end end, remove=function() end}
    end
    mp.add_forced_key_binding = function(key, _, fn) if key=='mouse_move' then move=fn end end
    local press, release
    mp.set_key_bindings = function(bindings, name)
      if name == 'candy-bar' then release, press = bindings[1][2], bindings[1][3] end
    end
    mp.enable_key_bindings = function() end
    local screen = require 'screen'
    local image = require 'image'
    require 'input'
    S.ready, S.duration, S.last = true, 1440, -math.huge
    values['mouse-pos'] = {hover=true,x=100,y=360}
    observed['display-fps']('display-fps', 240)
    screen.draw()
    idle()
    assert(not screen.visible and timers[#timers].after == 0.25)
    -- Coalesce mouse moves within one refresh interval.
    values['mouse-pos'].x = 640
    move()
    idle()
    local next_frame = timers[#timers]
    assert(math.abs(next_frame.after-1/240) < 1e-6)
    values['mouse-pos'].x = 420
    move()
    idle()
    assert(timers[#timers] == next_frame)
    clock = 1/240
    expire(clock)
    assert(updates == 1 and screen.visible and require('widgets').mx == 420)
    assert(values['video-sync'] == 'display-vdrop' and not image.on())
    S.pause = true
    observed['display-fps']('display-fps', 60)
    idle()
    assert(math.abs(timers[#timers].after-1/60) < 1e-6)
    clock = clock+1/60
    expire(0.017)
    local panels = require 'panels'
    panels.open('more')
    screen.draw()
    idle()
    assert(math.abs(timers[#timers].after-1/60) < 1e-6)
    panels.close()
    screen.draw()
    -- Release before the next redraw to exercise the final drag position.
    local volume
    for _, b in ipairs(require('widgets').hits) do
      if b.id == 'bar:volume' then volume = b end
    end
    local mouse = values['mouse-pos']
    mouse.x, mouse.y = volume.slide.x+volume.slide.w*0.5, volume.y+volume.h/2
    press()
    assert(S.drag and values.volume == 50)
    mouse.x = volume.slide.x+volume.slide.w*0.8
    move()
    screen.draw()
    assert(values.volume == 80)
    mouse.x = volume.slide.x+volume.slide.w*0.2
    release()
    assert(not S.drag and values.volume == 20)
    image.set(true)
    S.pause, S.last = false, -math.huge
    screen.draw()
    assert(not screen.visible and image.on() and values['video-sync'] == 'display-resample')
    S.wake()
    screen.draw()
    assert(values['video-sync'] == 'display-resample')
    image.set(false)
    assert(values['video-sync'] == 'display-vdrop')
    S.last = -math.huge
    screen.draw()
    assert(values['video-sync'] == 'audio' and not image.on())
  `, { lossless: false, opts: { thumbs: 'off' } })
})
test('El cursor sigue a los controles al desvanecerse, al pausar y en la ventana flotante', { skip }, () => {
  run(`
    mp.register_idle = function() end
    mp.get_osd_size = function() return 1280, 720 end
    mp.set_mouse_area = function() end
    mp.create_osd_overlay = function()
      return {update=function() end, remove=function() end}
    end
    local screen, panels = require 'screen', require 'panels'
    local function check(visible)
      screen.draw()
      assert(values['cursor-autohide'] == (visible and 'no' or 'always'))
      if not S.floating then assert(screen.visible == visible) end
    end
    S.ready = true
    for _, floating in ipairs({false, true}) do
      S.floating = floating
      S.wake()
      clock = clock+B.cfg.hide-0.1
      check(true)
      clock = clock+0.11
      check(false)
      observed.pause('pause', true)
      check(true)
      clock = clock+B.cfg.hide-0.1
      check(true)
      clock = clock+0.11
      check(false)
      -- Moving onto the pause button wakes the controls, but resting there must not pin them.
      values['mouse-pos'] = {hover=true, x=640, y=floating and 360 or 679}
      screen.moved = true
      check(true)
      clock = clock+B.cfg.hide+0.1
      check(false)
      values['mouse-pos'] = nil
      observed.pause('pause', false)
    end
    S.floating = false
    panels.open('more')
    clock = clock+B.cfg.hide+1
    check(true)
    panels.close()
    check(false)
    local mouse = {hover=true}
    values['mouse-pos'] = mouse
    local function hold(x, y)
      mouse.x, mouse.y, screen.moved = x, y, true
      check(true)
      clock = clock+B.cfg.hide+1
      check(true)
    end
    hold(640, 637) -- timeline
    hold(122, 679) -- volume
    hold(260, 679) -- clock
    hold(42, 40) -- back
    mouse.hover = false
    check(true)
    clock = clock+B.cfg.hide-0.1
    check(true)
    clock = clock+0.11
    check(false)
    mouse.hover, S.floating = true, true
    hold(640, 360) -- floating pause button
    mouse.x, screen.moved = 270, true
    check(true)
    clock = clock+B.cfg.hide+1
    check(false)
  `, { opts: { hide: 5, thumbs: 'off' } })
})
test('Al recorrer la barra solo se prepara la miniatura donde se detiene el ratón', { skip }, () => {
  run(`
    local thumbs = require 'thumbs'
    S.duration = 1440
    S.moved(100)
    for i=1,10 do thumbs.show(i*6, 200, 400) end
    assert(#opened == 0)
    expire(0.06)
    assert(#opened == 1 and B.has(table.concat(opened[1].args,' '), {'--start=60.00'}))
    opened[1].done()
    thumbs.show(90, 200, 400)
    thumbs.hide()
    expire(0.06)
    assert(#opened == 1)
  `)
})
test('Las miniaturas y los diálogos se leen con los mismos límites que el vídeo', { skip }, () => {
  run(`
    local thumbs, lines = require 'thumbs', require 'dialogue'
    S.duration = 100
    S.moved(60)
    thumbs.show(60, 200, 400)
    expire(0.05)
    local function ending(args, n) return table.concat(args, ' ', #args-n+1) end
    assert(ending(opened[1].args, 4) == '--demuxer=mkv --limite -- D:/Serie - 01.mkv')
    local track = {type='sub', id=1, selected=true, codec='subrip'}
    values['track-list'] = {track}
    lines.load()
    assert(ending(opened[2].args, 4) == '--demuxer=mkv --limite -- D:/Serie - 01.mkv')
    track.id, track.external, track['external-filename'] = 2, true, '--script=a.srt'
    lines.load()
    assert(ending(opened[3].args, 6)
      == '--demuxer=mkv --limite --demuxer=lavf --access-references=no -- --script=a.srt')
  `)
})
test('Un subtítulo manipulado no bloquea los controles', { skip }, () => {
  run(`
    local lines = require 'dialogue'
    values['track-list'] = {{type='sub', id=1, selected=true, codec='subrip'}}
    local file = io.open('text-1.srt', 'wb')
    for _, text in ipairs({'<i>Hola</i> {\\\\an8}mundo', ('<'):rep(300000), ('{a'):rep(150000), ('1'):rep(300000)}) do
      file:write('00:00:01,000 --> 00:00:02,000\\n', text, '\\n\\n')
    end
    file:write('00:00:03,000 --> 00:00:04,000\\n{\\\\clip(m ', ('1 2 '):rep(5000), ')}Cartel\\n\\n')
    file:close()
    B.write('text-1.json', {start=0})
    lines.load()
    S.furthest = 10
    local start = os.clock()
    opened[1].done()
    assert(os.clock()-start < 1)
    assert(lines.lines()[1].text == 'Hola mundo')
    assert(lines.lines()[#lines.lines()].text == 'Cartel')
  `)
})
test('Solo los vídeos que se sueltan en la ventana pasan a la cola', { skip }, () => {
  run(`
    require 'episode'
    local removed = 0
    local send = mp.commandv
    mp.commandv = function(name, ...)
      if name == 'playlist-remove' then removed = removed+1 else send(name, ...) end
    end
    values.playlist = {{filename='D:/1.mkv'}, {filename='D:/2.mkv'}, {filename='D:/3.mkv', ['playlist-path']='D:/1.mkv'}}
    observed['playlist-count'](nil, 3)
    assert(#S.queue == 1 and S.queue[1].path == 'D:/2.mkv' and removed == 2)
  `)
})
test('mpv informa de pausas, velocidad y cortes de reproducción', { skip }, () => {
  const rows = run(`
    S.ready, S.live = true, true
    observed.speed('speed', 1.5)
    observed.pause('pause', true)
    local paused = B.read('status.json')
    observed.pause('pause', false)
    local playing = B.read('status.json')
    S.starved = true
    S.save()
    local waiting = B.read('status.json')
    S.starved = false
    S.live = false
    S.save()
    B.write('result.json', {paused, playing, waiting, B.read('status.json')})
  `)
  assert.deepEqual(
    rows.map(({ live, paused, buffering, speed }) => [live, paused, buffering, speed]),
    [
      [true, true, false, 1.5],
      [true, false, false, 1.5],
      [true, false, true, 1.5],
      [false, false, false, 1.5],
    ],
  )
})
test('El menú de Discord permite ocultar la sesión y respeta el modo sin historial', { skip }, () => {
  const script = `
    local panels = require 'panels'
    local W = require 'widgets'
    S.ready = true
    panels.open('more')
    W.list = function(_, _, rows)
      for _, row in ipairs(rows) do
        if row.id == 'panel:discord' then
          local before = S.hideDiscord
          row.fn()
          local after = B.read('status.json').hideDiscord
          row.fn()
          B.write('result.json', {before, after, B.read('status.json').hideDiscord})
        end
      end
    end
    panels.draw()
  `
  assert.equal(run(script), undefined)
  assert.equal(run(script, { opts: { discord: true, private: true } }), undefined)
  const session = (hideDiscord) => run(script, { opts: { discord: true, hideDiscord } })
  assert.deepEqual(session(false), [false, true, false])
  assert.deepEqual(session(true), [true, false, true])
})
test(
  'Controles, pistas y menús de cada skin en ventanas grandes y pequeñas',
  { skip: !existsSync(mpv) || process.platform !== 'win32' },
  () => {
    const dir = mkdtempSync(join(tmpdir(), 'candyplay-check-'))
    try {
      cpSync(resolve('src-tauri/src/player/lua'), join(dir, 'candy'), { recursive: true })
      writeFileSync(
        join(dir, 'candy', 'main.lua'),
        `
    local w,h=1280,720
    mp.get_osd_size=function() return w,h end
    mp.set_mouse_area=function() end
    local overlay={update=function()end, remove=function()end}
    mp.create_osd_overlay=function() return overlay end
    local B=require 'base'
    local S=require 'state'
    local W=require 'widgets'
    local D=require 'draw'
    local screen=require 'screen'
    local panels=require 'panels'
    S.ready=true
    S.duration,S.position=1420,494
    local chosen=B.cfg.controls
    local every={'next','smooth','speed','full','shot','list','float'}
    for _,controls in ipairs({chosen,every}) do
    B.cfg.controls=controls
    for _,width in ipairs({620,640,680,810,900,1024,1280,1920}) do
      w,h=width,math.floor(width*9/16)
      for _,size in ipairs({85,100,115}) do
        B.cfg.size=size
        S.last=B.now()-B.cfg.hide+0.12
        screen.draw()
        assert(overlay.data:find('08:14',1,true))
        local ids={}
        local right=0
        for _,b in ipairs(W.hits) do
          ids[b.id]=true
          assert(b.x>=0 and b.x+b.w<=D.w+1, b.id..' fuera de la ventana')
          if b.id~='bar:time' and b.id~='bar:quit' and not b.id:find('^window:') then
            assert(b.x>=right-1, b.id..' solapado en '..width..'/'..size..' x='..b.x..' borde='..right)
            right=b.x+b.w
          end
        end
        assert(ids['bar:pause'] and ids['bar:tracks'] and ids['bar:time'])
        assert(ids['bar:more'] and ids['bar:full'], 'Falta un acceso en la barra')
        assert(ids['bar:quit'] and ids['window:minimize'] and ids['window:maximize'] and ids['window:close'])
        for _,panel in ipairs({'tracks','more','picture','list','speed'}) do
          panels.open(panel)
          screen.draw()
          assert(#W.hits>0)
          for _,b in ipairs(W.hits) do
            if b.w>0 then
              assert(b.x>=0 and b.x+b.w<=D.w+1 and b.y>=0 and b.y+b.h<=D.h+1, b.id..' fuera del vídeo')
            end
          end
          panels.close()
        end
        for _,case in ipairs({{'scale','fsr'},{'tune','fsr'},{'tune','sgsr'},{'tune','anime4k'},{'lsfg'},{'smooth'}}) do
          require('scaler').wanted=case[2] or 'off'
          panels.open(case[1])
          screen.draw()
          assert(S.panel==case[1])
          local box=W.panel
          assert(box.x>=0 and box.x+box.w<=D.w and box.y+box.h<=D.h, case[1]..' no cabe en '..width..'/'..size)
          local count=0
          for _,b in ipairs(W.hits) do
            if b.id:find('^panel:') then
              count=count+1
              if b.w>0 then assert(b.x>=box.x and b.x+b.w<=box.x+box.w and b.y+b.h<=box.y+box.h, b.id..' fuera del panel') end
            end
          end
          assert(count>=6 and (case[1]~='smooth' or D.h<=420 or count==9), case[1]..' tiene '..count..' controles')
          panels.close()
        end
        require('scaler').wanted='off'
      end
    end
    end
    local function bar_at(width,height,controls)
      w,h,B.cfg.size,B.cfg.controls=width,height,100,controls
      S.last=B.now()
      screen.draw()
      local ids={}
      for _,b in ipairs(W.hits) do ids[b.id]=true end
      return ids
    end
    for _,width in ipairs({1280,1920}) do
      local ids=bar_at(width,width*9/16,every)
      for _,name in ipairs({'next','speed','full','shot','list','float'}) do assert(ids['bar:'..name], 'Falta '..name) end
      assert(ids['bar:fluid'] or ids['bar:original'], 'Falta Fluidez')
    end
    local compact=bar_at(900,506,chosen)
    assert(compact['bar:fluid'] or compact['bar:original'], 'Falta Fluidez en la barra compacta')
    B.cfg.size=115
    -- Capture mpv's bindings so the test can invoke the handlers directly.
    local keys={}
    mp.add_forced_key_binding=function(key, _, fn) keys[key]=fn end
    local click, click_video
    mp.set_key_bindings=function(bindings, name)
      if name=='candy-panel' then click=bindings[1][3] end
      if name=='candy-video' then click_video=bindings[1][2] end
    end
    mp.enable_key_bindings=function() end
    require 'input'
    w,h=680,460
    S.last=-math.huge
    screen.draw()
    assert(not screen.visible)
    local native=mp.get_property_native
    local mouse={x=340,y=230,hover=true}
    mp.get_property_native=function(name, ...)
      if name=='mouse-pos' then return mouse end
      return native(name, ...)
    end
    local function move(y)
      mouse.y=y
      keys.mouse_move()
      screen.draw()
    end
    mouse.hover=false
    move(230)
    assert(not screen.visible, 'El ratón fuera de la ventana no debe revelar los controles')
    mouse.hover=true
    move(230)
    assert(screen.visible, 'Mover el ratón por el centro debe revelar los controles')
    assert(mp.get_property('cursor-autohide')=='no')
    keys[B.cfg.keys.hide]()
    assert(not screen.visible and mp.get_property('cursor-autohide')=='always')
    move(230)
    assert(screen.visible and mp.get_property('cursor-autohide')=='no')
    local actions=require 'actions'
    local pause, paused=actions.pause, false
    actions.pause=function() paused=true end
    click_video()
    actions.pause=pause
    assert(paused, 'Un clic en el centro debe seguir pausando el vídeo')
    S.last=B.now()-B.cfg.hide-1
    screen.draw()
    assert(not screen.visible, 'Los controles deben ocultarse con el ratón quieto')
    assert(mp.get_property('cursor-autohide')=='always')
    move(440)
    assert(screen.visible, 'Acercarse al borde debe revelar los controles')
    S.last=B.now()-B.cfg.hide-1
    screen.draw()
    assert(screen.visible and mp.get_property('cursor-autohide')=='no')
    keys[B.cfg.keys.hide]()
    screen.draw()
    assert(not screen.visible and mp.get_property('cursor-autohide')=='always')
    move(440)
    mp.get_property_native=native
    B.cfg.keys.full='v'
    S.focus='bar:full'
    screen.draw()
    assert(overlay.data:find('}Pantalla completa\\n',1,true) and overlay.data:find('}V',1,true))
    S.focus='bar:more'
    keys.ENTER()
    assert(S.panel=='more' and not S.focus)
    keys.KP_ENTER()
    assert(S.focus=='panel:tracks' and S.panel=='more' and not S.fullscreen)
    keys.ENTER()
    assert(S.panel=='tracks' and S.parent)
    keys.ESC()
    assert(S.focus=='panel:tracks' and S.panel=='more')
    S.focus='panel:picture'
    keys.ENTER()
    assert(S.panel=='picture' and S.parent)
    S.focus='panel:scale'
    keys.ENTER()
    assert(S.panel=='scale')
    keys.ESC()
    assert(S.panel=='picture' and S.focus=='panel:scale')
    keys.ESC()
    assert(S.panel=='more' and S.focus=='panel:picture')
    for i=1,24 do
      if S.focus=='panel:help' then break end
      keys.DOWN()
    end
    assert(S.focus=='panel:help' and S.scroll>0)
    local offset=S.scroll
    keys.ENTER()
    assert(S.panel=='help' and S.parent)
    keys.ESC()
    assert(S.panel=='more' and S.scroll==offset and S.focus=='panel:help')
    keys.ESC()
    assert(not S.panel and S.focus=='bar:more')
    -- Press Escape twice without moving focus inside the panel.
    local quits=0
    local quit=S.quit
    S.quit=function() quits=quits+1 end
    for _,id in ipairs({'bar:more','bar:tracks'}) do
      S.focus=id
      screen.draw()
      keys.ENTER()
      assert(S.panel and not S.focus)
      keys.ESC()
      assert(not S.panel and S.focus==id)
      keys.ESC()
      assert(not S.focus and quits==0)
    end
    S.quit=quit
    S.focus='bar:more'
    keys.mouse_move()
    assert(not S.focus)
    S.focus='bar:more'
    screen.draw()
    keys.ENTER()
    mouse={x=(W.panel.x+5)*D.scale,y=(W.panel.y+5)*D.scale}
    mp.get_property_native=function(name, ...)
      if name=='mouse-pos' then return mouse end
      return native(name, ...)
    end
    click()
    assert(S.panel=='more')
    mouse.x=1
    click()
    assert(not S.panel)
    mp.get_property_native=native
    panels.open('more')
    screen.draw()
    S.focus='panel:speed'
    keys.ENTER()
    assert(S.panel=='speed' and S.parent)
    keys.RIGHT()
    keys.DOWN()
    assert(S.focus=='panel:rate4')
    keys.ENTER()
    assert(not S.panel and S.speed==1.5 and S.toast.text:find('1,5×',1,true))
    panels.open('speed')
    keys.RIGHT()
    keys.RIGHT()
    keys.ENTER()
    assert(S.speed==1 and B.read('status.json').speed==1)
    S.focus=nil
    mp.set_property_bool('mute',true)
    require('actions').set_volume(42)
    assert(not mp.get_property_bool('mute') and mp.get_property_number('volume')==42)
    mp.set_property_bool('mute',true)
    local A=require 'actions'
    A.volume(-5)
    assert(mp.get_property_bool('mute') and S.volume==37)
    A.volume(5)
    assert(not mp.get_property_bool('mute') and S.volume==42)
    A.set_volume(0)
    A.mute()
    assert(S.toast.text=='Silenciado')
    A.mute()
    assert(S.toast.text=='Volumen  0 %')
    A.set_volume(42)
    local bar=require 'bar'
    screen.draw()
    S.focus='window:close'
    for _,skip in ipairs({false,true}) do
      D.data={}
      bar.hint(true,skip)
      local text=table.concat(D.data,'|')
      local y=tonumber(text:match('pos%([%d.-]+,([%d.-]+)%)[^|]*Cerrar'))
      assert(y and y/D.scale<100, 'Ayuda lejos de su botón: '..tostring(y))
    end
    S.focus=nil
    local tracks=require 'tracks'
    local ambiguous=tracks.ambiguous
    tracks.ambiguous=function()
      return {{id=1,type='sub',lang='spa',codec='ass',selected=true},{id=2,type='sub',lang='spa',codec='subrip'}}
    end
    for _,height in ipairs({460,360}) do
      h=height
      panels.open('doubt')
      screen.draw()
      assert((overlay.data:find('Hay 2 pistas en español',1,true)~=nil)==(D.h>420))
      assert(overlay.data:find('Español  Pista 1',1,true) and overlay.data:find('En prueba  ass',1,true))
      assert(overlay.data:find('Probar pista  subrip',1,true))
      for _,b in ipairs(W.hits) do assert(b.w==0 or b.y+b.h<=D.h+1, b.id..' fuera del vídeo') end
      panels.close()
    end
    h=460
    tracks.ambiguous=ambiguous
    panels.open('lines')
    require('panel_lines').type(string.rep('x',60))
    screen.draw()
    assert(not overlay.data:find(string.rep('x',45),1,true))
    S.focus='panel:clear'
    keys.ENTER()
    assert(overlay.data:find('Escribe parte de la frase',1,true))
    keys.ENTER()
    assert(S.panel=='tracks')
    panels.open('diagnosis')
    for i=1,13 do keys.TAB() end
    assert(S.focus=='panel:metric15' and S.scroll>0)
    panels.open('tracks')
    local draw=panels.draw
    local rows={}
    for i=1,12 do rows[i]=W.fact('Pista',tostring(i)) end
    rows[13]=W.stepper('panel:sync','Sincronía','0',function()end)
    panels.draw=function() W.list(410,'Pistas',rows,panels.close) end
    keys.TAB()
    assert(S.focus=='panel:sync:less' and S.scroll>0)
    keys.TAB()
    assert(S.focus=='panel:sync:more')
    panels.close()
    panels.draw=draw
    require('fps').text=function() return '24 / 240' end
    S.fps=true
    for _,floating in ipairs({false,true}) do
      S.floating=floating
      S.last=B.now()
      screen.draw()
      local _,y=overlay.data:match('pos%(([%d.]+),([%d.]+)%)[^\\n]*24 / 240')
      assert(y, 'Falta el contador')
      for _,b in ipairs(W.hits) do
        if b.x<120 and b.y<120 then assert(b.y+b.h<=y-13+1, b.id..' bajo el contador') end
      end
    end
    S.floating,S.fps=false,false
    screen.draw()
    assert(not overlay.data:find('24 / 240',1,true))
    local window=require 'window'
    window.fullscreen()
    assert(B.read('window.json').fullscreen and not B.read('window.json').floating)
    screen.draw()
    for _,b in ipairs(W.hits) do assert(not b.id:find('^window:')) end
    window.float()
    assert(B.read('window.json').floating)
    window.drag()
    assert(B.read('window.json').action=='drag')
    window.float()
    assert(B.read('window.json').fullscreen and not B.read('window.json').floating)
    window.fullscreen()
    assert(not B.read('window.json').fullscreen)
    window.minimize()
    assert(B.read('window.json').action=='minimize')
    window.maximize()
    assert(B.read('window.json').action=='maximize')
    B.write('verified.json',{skin=B.cfg.skin})
    mp.commandv('quit')
  `,
      )
      for (const skin of Object.keys(skins)) {
        writeFileSync(
          join(dir, 'session.json'),
          JSON.stringify({
            title: 'Serie internacional (星空と月)',
            label: 'T2 E7',
            path: 'test.mp4',
            opts: {
              ...defaults,
              tuning,
              skin,
              queue: [],
              episodes: [],
              next: { id: 8, label: 'Episodio 8' },
            },
            lossless: true,
            texts: locales.es.player,
          }),
        )
        const proc = spawnSync(
          mpv,
          [
            '--no-config',
            '--no-terminal',
            '--no-osc',
            '--vo=null',
            '--ao=null',
            '--force-window=no',
            '--idle=yes',
            '--load-scripts=no',
            '--log-file=run.log',
            '--script=candy',
          ],
          { cwd: dir, windowsHide: true, timeout: 4500 },
        )
        const tail = () =>
          readFileSync(join(dir, 'run.log'), 'utf8')
            .split('\n')
            .filter((line) => line.includes('candy]'))
            .slice(-15)
            .join('\n')
        assert.equal(proc.status, 0, tail())
        assert.equal(JSON.parse(readFileSync(join(dir, 'verified.json'), 'utf8')).skin, skin)
      }
    } finally {
      rmSync(dir, { recursive: true, force: true })
    }
  },
)
test('Los números, las teclas, los plurales y las pistas siguen el idioma elegido', { skip }, () => {
  const script = `
    local tracks = require 'tracks'
    B.write('result.json', {B.seconds(-0.5), B.rate(1.25), B.keyname('Ctrl+O'), B.keyname('Shift+PGUP'), B.keyname(''),
      B.t('list.videosAdded', {n=1}), B.t('list.videosAdded', {n=2}), tracks.label({lang='ja', type='audio'}),
      tracks.label({lang='es', type='sub', title='Signs'}), B.t('nada')})
  `
  assert.deepEqual(run(script), [
    '-0,5 s',
    '1,25×',
    'Ctrl+Mayús+O',
    'Mayús+Re Pág',
    'Sin tecla',
    '1 vídeo añadido a la cola',
    '2 vídeos añadidos a la cola',
    'Japonés',
    'Español (Solo carteles y canciones)',
    'nada',
  ])
  assert.deepEqual(run(script, { language: 'en' }), [
    '-0.5 s',
    '1.25×',
    'Ctrl+Shift+O',
    'Shift+PgUp',
    'No key',
    '1 video added to the queue',
    '2 videos added to the queue',
    'Japanese',
    'Spanish (Signs & songs)',
    'nada',
  ])
})
