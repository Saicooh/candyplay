import { test } from 'node:test'
import { run, skip } from './lua.mjs'
import { reactions } from '../src/lib/reactions.ts'

const luaList = (list) => `{${list.map((k) => `'${k}'`).join(', ')}}`

const prepare = `
  local handlers, keys, sent, orders, pressed = {}, {}, {}, {}, {}
  mp.register_script_message = function(name, fn) handlers[name] = fn end
  local real, bind, unbind = mp.commandv, mp.add_forced_key_binding, mp.remove_key_binding
  mp.commandv = function(...)
    local a = {...}
    -- mpv sends it to this script too, and there a shortcut answers to its name.
    assert(a[1] ~= 'script-message' or not handlers[a[2]], a[2])
    if a[1] == 'script-message' and a[2] == 'candy-ask' then sent[#sent+1] = B.util.parse_json(a[3])
    elseif a[1] == 'cycle' then values[a[2]] = not values[a[2]]; orders[#orders+1] = a
    else orders[#orders+1] = a end
  end
  mp.add_forced_key_binding = function(key, name, fn, options) keys[key] = fn; pressed[name] = key; handlers[name] = fn; bind(key, name, fn, options) end
  mp.remove_key_binding = function(name) if pressed[name] then keys[pressed[name]] = nil end; unbind(name) end
  local typing, sections = {}, {}
  -- mpv takes the keyboard before the script knows about the key.
  keys.y = function()
    assert(sections['candy-talk'].on and sections['candy-talk'].text:find('^y enable%-section candy%-typing exclusive;'))
    sections['candy-typing'].on = 'exclusive'
    typing['candy-chat']()
  end
  mp.add_key_binding = function(_, name, fn) typing[name] = fn; handlers[name] = fn end
  mp.input_define_section = function(name, text) sections[name] = {text=text} end
  mp.input_enable_section = function(name, flags) sections[name].on = flags or true end
  mp.input_disable_section = function(name) sections[name].on = nil end
  local clicks, set_bindings = {}, mp.set_key_bindings
  mp.set_key_bindings = function(list, name, ...)
    for _, b in ipairs(list) do clicks[name..':'..b[1]] = b[2] end
    set_bindings(list, name, ...)
  end
  -- Several modules watch the same property.
  local watch = mp.observe_property
  mp.observe_property = function(name, kind, fn)
    local before = observed[name]
    watch(name, kind, before and function(...) before(...); fn(...) end or fn)
  end
  values.pause, values.speed = false, 1
  values['input-bindings'] = {{key='.', cmd='frame-step', section='default'}, {key='PGUP', cmd='add chapter 1', section='default'},
    {key='SPACE', cmd='cycle pause', section='default'}, {key='NEXT', cmd='playlist-next', section='default'},
    {key='x', cmd='script-binding other/pause', section='default'}, {key='z', cmd='seek 9', section='other'}}
  mp.command = function(text) orders[#orders+1] = {text} end
  local layers, create = {}, mp.create_osd_overlay
  mp.get_osd_size = function() return 1280, 720 end
  mp.create_osd_overlay = function(kind) local o = create(kind); layers[#layers+1] = o; return o end
  local after = mp.add_timeout
  mp.add_timeout = function(...) local timer = after(...); timer.due = clock+timer.after; return timer end
  local statuses, spoken = {}, {}
  B.session.announce = true
  B.write = function(name, data)
    if name == 'status.json' then statuses[#statuses+1] = data elseif name == 'title.json' then spoken[#spoken+1] = data end
  end
  B.session.title, B.session.label = 'Serie', 'T1 · Episodio 7'
  require 'player'
  local room, screen, panels, W, A = require 'room', require 'screen', require 'panels', require 'widgets', require 'actions'
  local episode, marks, chat, company = require 'episode', require 'marks', require 'chat', require 'room_screen'
  local floats, people = require 'floats', require 'people'
  local t = B.t
  local function tell(message) handlers.room(B.util.format_json(message)) end
  local function person(id, name, more)
    local p = {id=id, name=name, color='#4FC3F7', here=true, player='ready', match='same'}
    for k, v in pairs(more or {}) do p[k] = v end
    return p
  end
  local me, ana, beto = person('me', 'José'), person('a', 'Ana'), person('b', 'Beto')
  local current = {type='view', phase='playing', startsIn=0, rate=1, me='me', host='me', can=true, lead=true, lost=false,
    link='https://rooms.example.org/r/ABCDEFGH#JKMNPQRS', code='ABCD-EFGH-JKMN-PQRS', check=false, people={me, ana, beto},
    waiting={}, knocks={}, last={n=1, kind='play', by='a', position=100}}
  -- Each view keeps what the previous one said.
  local function view(changes)
    for k, v in pairs(changes or {}) do current[k] = v end
    tell(current)
  end
  local function did(kind, by, more)
    local last = {n=current.last.n+1, kind=kind, by=by, position=S.position}
    for k, v in pairs(more or {}) do last[k] = v end
    view({last=last})
  end
  local function toast() return S.toast and S.toast.text end
  local function hit(id) for _, h in ipairs(W.hits) do if h.id == id then return h end end end
  local function layer(z)
    for _, o in ipairs(layers) do if not o.hidden and (o.z or 0) == z then return o.data or '' end end
    return ''
  end
  local function drawn()
    screen.draw()
    return layer(0)
  end
  -- Let the time go by, drawing as the real clock does.
  local function play(to)
    while clock < to-1e-6 do
      clock = math.min(to, clock+0.02)
      local due = timers
      timers = {}
      for _, timer in ipairs(due) do
        if clock < timer.due then timers[#timers+1] = timer elseif not timer.dead then timer.fn() end
      end
      screen.draw()
    end
  end
  local function point(x, y) values['mouse-pos'] = {x=x*require('draw').scale, y=y*require('draw').scale, hover=true} end
  local function said(from, text, more)
    local message = {type='said', from=from.id, name=from.name, color=from.color, text=text, mine=from.id == 'me', at=1767052800000+clock*1000}
    for k, v in pairs(more or {}) do message[k] = v end
    tell(message)
  end
  local function shows(text) return drawn():find(text, 1, true) ~= nil end
  local function count(command) local n = 0; for _, o in ipairs(orders) do if o[1] == command then n = n+1 end end return n end
  local function closed() return count('quit') > 0 end
  S.position, S.duration, S.ready, S.live = 754, 1440, true, true
`
const done = '\n mp.commandv = real'
const room = (script, { opts, ...rest } = {}) =>
  run(prepare + script + done, {
    ...rest,
    opts: { room: 7, keys: { pause: 'SPACE', quit: 'q', room: 'j', chat: 'y', next: 'n' }, ...opts },
  })
const next = { id: 8, label: 'T1 · Episodio 8' }

test('Sin sala no queda nada de ella', { skip }, () => {
  room(
    `
    assert(not handlers.room and #sent == 0 and not room.on and not S.own_speed)
    assert(not keys.j and not sections['candy-talk'] and not keys['1'] and not keys['['])
    observed.speed(nil, 1.5)
    S.save()
    assert(S.speed == 1.5 and statuses[#statuses].speed == 1.5)
    observed.pause(nil, true)
    assert(spoken[#spoken]:find(B.clock(754), 1, true))
    A.pause()
    assert(count('cycle') == 1)
    screen.draw()
    assert(not hit('bar:room'))
    panels.open('more')
    screen.draw()
    assert(not hit('panel:room'))
    panels.close()
    panels.open('help')
    screen.draw()
    for _, row in ipairs(S.rows) do assert(not (row.name or ''):find('Sala', 1, true)) end
    panels.close()
    chat.open()
    assert(not chat.on)
    S.position = 1440
    observed['eof-reached'](nil, true)
    assert(closed())
  `,
    {
      opts: {
        room: undefined,
        help: [
          ['room', 'Sala'],
          ['pause', 'Pausar'],
        ],
      },
    },
  )
})
test('Avisa de lo que hacen los demás, una vez y sin contar lo propio', { skip }, () => {
  room(`
    assert(sent[1].type == 'hello')
    view()
    assert(not S.toast)
    did('pause', 'a', {position=754})
    assert(toast() == 'Ana pausó en 12:34')
    S.toast = nil
    view()
    assert(not S.toast)
    did('play', 'me')
    assert(not S.toast)
    did('seek', 'b', {from=300, position=750})
    assert(toast() == 'Beto saltó a 12:30')
    S.toast = nil
    did('seek', 'b', {from=300, position=310})
    assert(toast() == 'Beto avanzó 10 s')
    did('seek', 'b', {from=310, position=305})
    assert(toast() == 'Beto retrocedió 5 s')
    S.toast = nil
    view({rate=1.25, last={n=20, kind='rate', by='a', position=754}})
    assert(toast() == 'Ana puso la velocidad en 1,25×')
    S.toast = nil
    did('stall', 'b')
    assert(toast() == 'Beto se quedó sin datos')
    S.toast = nil
    did('seek', nil, {from=10, position=700})
    assert(not S.toast)
  `)
})
test('Reconoce los saltos de la introducción y junta los avisos que llegan a la vez', { skip }, () => {
  room(`
    S.marks = {intro={from=60, to=150}}
    view()
    did('seek', 'a', {from=70, position=150})
    assert(toast() == 'Ana saltó la introducción')
    S.toast = nil
    local carla, dani = person('c', 'Carla'), person('d', 'Dani')
    view({people={me, ana, beto, carla}})
    assert(toast() == 'Carla entró en la sala')
    clock = 1
    view({people={me, ana, beto, carla, dani}})
    assert(toast() == 'Carla y Dani entraron en la sala')
    did('pause', 'b', {position=754})
    assert(toast() == 'Carla y Dani entraron en la sala  ·  Beto pausó en 12:34')
    did('play', 'b')
    assert(toast() == 'Carla y Dani entraron en la sala  ·  Beto reanudó el vídeo')
    S.toast = nil
    view({people={me, beto, carla, dani}})
    assert(toast() == 'Ana salió de la sala')
    S.toast = nil
    view({people={me, person('b', 'Beto', {player='away'}), carla, dani}})
    assert(toast() == 'Beto cerró el vídeo')
    S.toast = nil
    view({host='c'})
    assert(toast() == 'Ahora la sala es de Carla')
    view({can=false})
    assert(toast() == 'Solo Carla controla la reproducción')
    view({host='me', can=true})
    assert(toast() == 'Ahora la sala es tuya')
  `)
})
test('Espera a los demás sin molestar y quien lleva la sala puede empezar', { skip }, () => {
  room(`
    view()
    did('seek', 'me', {from=10})
    view({phase='waiting', waiting={'a', 'b'}})
    values.pause = true
    observed.pause(nil, true)
    clock = 0.5
    assert(not shows('Esperando'))
    clock = 0.7
    assert(shows('Esperando a Ana y Beto…') and not hit('room:force'))
    assert(not room.still())
    clock = 4.1
    screen.draw()
    hit('room:force').fn()
    assert(sent[#sent].type == 'force')
    screen.draw()
    assert(not hit('room:force'))
    view({phase='playing', waiting={}})
    assert(not shows('Esperando'))
    view({phase='waiting', waiting={'b'}, host='a'})
    clock = 10
    assert(shows('Esperando a Beto…') and not hit('room:force'))
    view({waiting={'me'}})
    assert(shows('La sala te espera…'))
  `)
})
test('Cuenta atrás, puerta de espera y conexión perdida', { skip }, () => {
  room(`
    view()
    view({startsIn=900})
    assert(not room.count())
    view({startsIn=2900})
    assert(math.ceil(room.count()) == 3)
    clock = 1
    view({startsIn=1880})
    assert(math.ceil(room.count()) == 2 and shows('}2'))
    clock = 1.8
    view({startsIn=1100})
    assert(math.ceil(room.count()) == 2)
    clock = 3
    assert(not room.count())
    view({phase='paused', startsIn=0, check=true})
    assert(shows('Reproduce para empezar'))
    view({host='a'})
    assert(shows('Falta que todos estén listos'))
    view({check=false, phase='playing', lost=true})
    S.toast = nil
    assert(not shows('Reconectando'))
    clock = 5
    assert(shows('Reconectando con la sala…'))
    local before = #sent
    room.react('heart')
    room.rate(1.5)
    room.pick({id=3})
    assert(#sent == before and #timers >= 0 and toast() == t('room.offline') and S.speed == 1)
    A.pause()
    assert(count('cycle') == 1)
    view({lost=false})
    assert(toast() == 'De vuelta en la sala' and not shows('Reconectando'))
  `)
})
test('Las reacciones se ven al pulsar y viajan agrupadas', { skip }, () => {
  room(`
    view()
    screen.draw()
    -- Someone who presses as fast as they can.
    for i = 1, 60 do
      keys['1']()
      play(0.1*i)
    end
    local messages, times = 0, 0
    for _, m in ipairs(sent) do
      if m.type == 'react' then
        assert(m.kind == 'heart' and m.times <= 20)
        messages, times = messages+1, times+m.times
      end
    end
    assert(messages <= 11 and times >= 50, messages..' '..times)
    assert(not S.toast)
    -- There is always one left for what the person writes.
    assert(room.say('hola') and sent[#sent].text == 'hola')
    play(8)
    times = 0
    for _, m in ipairs(sent) do times = times+(m.times or 0) end
    assert(times == 60)
    local last = room.messages[#room.messages]
    assert(last.react == 'heart' and last.times == 60 and #room.messages == 1)
    -- One's own don't come back.
    said(me, nil, {react='heart'})
    assert(last.times == 60)
    said(ana, nil, {react='poop'})
    assert(#room.messages == 1)
  `)
})
test('Las reacciones de los demás suben, se cuentan y desaparecen', { skip }, () => {
  const script = (still) => `
    B.cfg.reducedMotion = ${still}
    view()
    screen.draw()
    assert(not floats.moving() and layer(1) == '')
    said(ana, nil, {react='fire', times=5})
    play(0.6)
    assert(floats.moving() and layer(1):find('Ana', 1, true))
    assert(layer(1):find('×5', 1, true), layer(1))
    local function heights()
      local list = {}
      for y in layer(1):gmatch('\\\\org%([%d%.%-]+,([%d%.%-]+)%)') do list[#list+1] = tonumber(y) end
      return list
    end
    local before = heights()[1]
    play(1.6)
    if ${still} then assert(heights()[1] == before) else assert(math.min(unpack(heights())) < before-60) end
    play(4)
    assert(not floats.moving() and layer(1) == '')
    -- A stream of them never hides the video.
    for i = 1, 40 do said(beto, nil, {react='wow', times=20}) end
    play(5)
    local _, shapes = layer(1):gsub('\\n', '')
    assert(shapes < 700, shapes)
    play(9)
    assert(layer(1) == '')
    -- A version without counts sends them one by one, and nonsense counts as one.
    said(ana, nil, {react='clap'})
    said(ana, nil, {react='clap', times=1e9})
    assert(room.messages[#room.messages].times == 21)
    tell({type='over', reason='ended'})
    assert(not floats.moving() and layer(1) == '')
  `
  room(script(false))
  room(script(true))
})
test('Mientras se escribe, ninguna tecla llega al reproductor', { skip }, () => {
  room(`
    view()
    keys.y()
    assert(chat.on and sections['candy-typing'].on == 'exclusive')
    local function type_text(text) for _, c in ipairs(B.chars(text)) do typing['candy-typed']({event='down', key_text=c}) end end
    local function press(key) typing['candy-typing-'..key]() end
    type_text('Qué frío, ñandú')
    typing['candy-typed']({event='up', key_text='x'})
    typing['candy-typed']({event='down'})
    assert(count('cycle') == 0 and not values.pause)
    assert(shows('Qué frío, ñandú'))
    press('BS')
    press('LEFT')
    press('BS')
    type_text('m')
    press('END')
    press('KP5')
    press('HOME')
    type_text('¡')
    press('DEL')
    press('ENTER')
    assert(sent[#sent].type == 'say' and sent[#sent].text == '¡ué frío, ñamd5')
    -- The conversation goes on. A second Enter goes back to the video and leaves it in sight.
    assert(chat.on and chat.frame() and not shows('¡ué'))
    press('ENTER')
    assert(not chat.on and chat.frame() and not sections['candy-typing'].on)

    keys.y()
    values['clipboard/text'] = string.rep('ñ', 290)..'\\nuno\\tdos y muchas palabras de más'
    press('Ctrl+v')
    press('ENTER')
    assert(B.length(sent[#sent].text) == 300 and not sent[#sent].text:find('%c'))
    values['clipboard/text'] = nil
    press('Ctrl+v')
    type_text('   ')
    local before = #sent
    press('ENTER')
    assert(#sent == before and not chat.on)
    keys.y()
    type_text('hola mundo')
    press('Ctrl+BS')
    assert(shows('hola ') and not shows('mundo'))
    -- Closing it keeps what was written.
    press('ESC')
    assert(not chat.on and not chat.frame() and not shows('hola '))
    keys.y()
    assert(shows('hola '))
    press('PLAYPAUSE')
    assert(chat.on and count('cycle') == 1)
    view({can=false, host='a'})
    press('PLAYPAUSE')
    assert(count('cycle') == 1)
    -- A click on the video leaves the text, without stopping anybody.
    point(200, 300)
    press('MBTN_LEFT')
    assert(not chat.on and chat.frame() and count('cycle') == 1)
    keys.y()
    press('ESC')
    -- In the search for a phrase it is one more letter.
    panels.open('lines')
    keys.y()
    assert(not chat.on and not sections['candy-typing'].on)
  `)
})
test('Un mensaje sin conexión no se pierde', { skip }, () => {
  room(`
    view()
    keys.y()
    typing['candy-typed']({event='down', key_text='x'})
    view({lost=true})
    typing['candy-typing-ENTER']()
    assert(chat.on and toast() == t('room.offline'))
    view({lost=false})
    typing['candy-typing-ENTER']()
    assert(chat.on and sent[#sent].text == 'x' and not S.draft:find('x'))
  `)
})
test('Lo que se escribe sigue en el siguiente reproductor y nunca se vuelve un atajo', { skip }, () => {
  const opts = { next, autoNext: true }
  room(
    `
    view()
    S.position = 1440
    observed['eof-reached'](nil, true)
    clock = 7
    keys.y()
    typing['candy-typed']({event='down', key_text='h'})
    typing['candy-typed']({event='down', key_text='o'})
    clock = 30
    screen.draw()
    assert(#sent == 1 and S.card.till == 33)
    S.save()
    assert(statuses[#statuses].draft == 'ho')
    tell({type='open', id=8})
    assert(closed() and statuses[#statuses].draft == 'ho')
    typing['candy-typing-ESC']()
    S.save()
    assert(not statuses[#statuses].draft)
    -- The next player opens the chat too if it was in sight.
    chat.show()
    S.save()
    assert(statuses[#statuses].draft == '')
    clock = 34
    screen.draw()
    assert(sent[#sent].type == 'pick')
  `,
    { opts },
  )
  room(
    `
    assert(chat.on and sections['candy-typing'].on == 'exclusive')
    view()
    assert(shows('casi termino'))
    typing['candy-typing-ENTER']()
    assert(sent[#sent].text == 'casi termino' and chat.frame())
  `,
    { opts: { draft: 'casi termino' } },
  )
  room(`assert(not chat.on and chat.shown)`, { opts: { draft: '' } })
  room(`
    view()
    keys.y()
    typing['candy-typed']({event='down', key_text='l'})
    tell({type='over', reason='ended'})
    assert(not chat.on and sections['candy-typing'].on == 'exclusive')
    typing['candy-typed']({event='down', key_text='q'})
    S.save()
    assert(not closed() and not statuses[#statuses].draft)
    expire(2)
    assert(not sections['candy-typing'].on)
  `)
  room(`
    view()
    tell({type='over', reason='ended'})
    assert(not sections['candy-typing'].on)
  `)
})
test('Un doble clic no para el vídeo de los demás', { skip }, () => {
  const press = `
    local press = clicks['candy-video:mbtn_left']
    screen.near = false
    W.mx, W.my = 640, 360
    screen.pointer = function() end
  `
  room(`${press}
    view()
    screen.draw()
    press()
    press()
    clicks['candy-video:mbtn_left_dbl']()
    expire(0.3)
    assert(count('cycle') == 0 and S.fullscreen)
    press()
    assert(count('cycle') == 0)
    expire(0.3)
    assert(count('cycle') == 1 and orders[#orders][2] == 'pause')
  `)
  room(
    `${press}
    screen.draw()
    press()
    assert(count('cycle') == 1 and orders[#orders][2] == 'pause')
  `,
    { opts: { room: undefined } },
  )
})
test('Los mensajes caben, se van solos y quedan en el chat', { skip }, () => {
  room(`
    view()
    clock = 1
    said(ana, '{\\\\an5\\\\fs90}hola\\\\N'..string.rep('palabra ', 40))
    assert(not drawn():find('\\\\fs90', 1, true) and not drawn():find('\\\\N', 1, true))
    local first = room.messages[1]
    assert(#first.brief == 3 and first.brief[3]:match('…$') and first.longest <= 301)
    assert(spoken[#spoken]:find('Ana: ', 1, true))
    for i = 1, 6 do said(beto, 'mensaje '..i) end
    clock = 2
    S.wake()
    assert(shows('mensaje 6') and shows('mensaje 4') and not shows('mensaje 3'))
    assert(room.unread == 7 and hit('bar:chat').name == 'Chat, 7 mensajes sin leer')
    clock = 9
    S.wake()
    assert(not shows('mensaje 6'))
    hit('bar:chat').fn()
    screen.draw()
    assert(chat.on and room.unread == 0 and hit('bar:chat').name == 'Chat')
    play(10)
    assert(shows('mensaje 6') and shows('mensaje 1'))
    -- The text is whole here.
    assert(#first.parts > 3)
    typing['candy-typing-ENTER']()
    for i = 7, 40 do said(beto, 'mensaje '..i) end
    play(11)
    assert(shows('mensaje 40') and not shows('mensaje 7'))
    -- Whoever reads something from before keeps their place.
    local f = chat.frame()
    point(f.x+100, f.y+200)
    screen.draw()
    local volume = values.volume
    for i = 1, 4 do keys.WHEEL_UP() end
    play(12)
    assert(values.volume == volume and not shows('mensaje 40'))
    local text = layer(0)
    local reading = text:match('mensaje %d%d')
    said(beto, 'mensaje 41')
    play(13)
    assert(shows(reading) and not shows('mensaje 41') and shows('1 mensaje nuevo'))
    hit('chat:fresh').fn()
    play(14)
    assert(shows('mensaje 41') and not hit('chat:fresh'))
    -- What the person says is always in sight.
    for i = 1, 4 do keys.WHEEL_UP() end
    play(15)
    said(me, 'lo mío')
    play(16)
    assert(shows('lo mío') and room.unread == 0)
    -- Outside, the wheel is still for the volume.
    point(200, 300)
    screen.draw()
    keys.WHEEL_UP()
    assert(values.volume ~= volume)
    keys.ESC()
    assert(not chat.frame() and not closed())
    for i = 1, 200 do said(beto, 'n'..i) end
    assert(#room.messages == 150)
  `)
})
test('Con el chat abierto, el ratón solo levanta los controles en los bordes', { skip }, () => {
  room(`
    view()
    chat.show()
    clock = 1
    screen.draw()
    local function go(x, y) point(x, y); screen.moved = true; play(clock+0.1) end
    play(20)
    assert(not screen.visible)
    local f = chat.frame()
    go(400, 300)
    assert(not screen.visible and values['cursor-autohide'] == 'no')
    go(f.x+100, f.y+200)
    assert(not screen.visible)
    go(f.x+100, f.y+f.h-20)
    assert(not screen.visible)
    play(clock+15)
    assert(values['cursor-autohide'] == 'always')
    go(400, require('draw').h-40)
    assert(screen.visible)
    -- Back in the chat, they go away on their own.
    go(f.x+100, f.y+200)
    for i = 1, 80 do go(f.x+100+i%2, f.y+200) end
    assert(not screen.visible and values['cursor-autohide'] == 'no')
    chat.close()
    go(400, 300)
    assert(screen.visible)
  `)
})
test('El chat cuenta quién entra, y a quien está solo le da el código', { skip }, () => {
  room(`
    view({people={me}})
    chat.show()
    clock = 1
    screen.draw()
    assert(shows('Aún no hay nadie más') and shows(current.code))
    hit('chat:copy').fn()
    assert(values['clipboard/text'] == current.code)
    view({people={me, ana}})
    play(2)
    assert(shows('Ana entró en la sala') and not hit('chat:copy'))
    view({people={me}})
    play(3)
    assert(shows('Ana salió de la sala'))
    hit('chat:react-laugh').fn()
    assert(sent[#sent].kind == 'laugh' and room.messages[#room.messages].react == 'laugh')
    -- Another panel takes its place for a while.
    panels.open('more')
    screen.draw()
    assert(not chat.frame() and not hit('chat:close'))
    panels.close()
    screen.draw()
    hit('chat:close').fn()
    assert(not chat.shown)
  `)
})
test('El chat cabe junto a la tarjeta del final y deja sitio a los demás botones', { skip }, () => {
  room(
    `
    S.marks = {intro={from=700, to=800}}
    view()
    chat.show()
    clock = 1
    screen.draw()
    local f, skip = chat.frame(), hit('bar:intro')
    assert(skip.x+skip.w <= f.x)
    S.position = 1440
    observed['eof-reached'](nil, true)
    screen.draw()
    local card = hit('card:next')
    assert(card.x+card.w <= f.x and hit('chat:field'))
    -- The keyboard stays with the text in the floating window, where there is only a line.
    S.card = nil
    S.floating = true
    chat.open()
    screen.draw()
    assert(not chat.frame() and chat.line() and hit('chat:field'))
  `,
    { opts: { next, skipIntro: true } },
  )
})
test('El siguiente reproductor recuerda la conversación sin volver a anunciarla', { skip }, () => {
  room(`
    said(ana, 'hola', {old=true})
    view()
    clock = 1
    assert(#room.messages == 1 and #spoken == 0 and room.unread == 0 and not shows('hola') and not company.lively())
    chat.show()
    clock = 2
    assert(shows('hola'))
  `)
})
test('El panel muestra a las personas, copia el código y atiende la puerta', { skip }, () => {
  room(`
    local marta = {id='k', name='Marta', color='#00AA88'}
    view({people={me, ana, person('b', 'Beto', {player='loading'}), person('c', 'Carla', {match='missing', player='away'}),
      person('d', 'Dani', {match='different'}), person('e', 'Eva', {here=false})}})
    view({knocks={marta}})
    assert(spoken[#spoken] == 'Marta quiere entrar')
    screen.draw()
    assert(hit('room:admit') and hit('room:deny') and hit('bar:room'))
    assert(company.zones.door)
    hit('room:admit').fn()
    assert(sent[#sent].type == 'admit' and sent[#sent].id == 'k')
    screen.draw()
    assert(not hit('room:admit') and not company.zones.door)
    keys.j()
    view({knocks={marta}})
    clock = 1
    screen.draw()
    assert(not hit('room:admit'))
    local names = {}
    for _, r in ipairs(S.rows) do names[#names+1] = r.name end
    local all = table.concat(names, '|')
    for _, part in ipairs({'Ana, viendo', 'Beto, cargando', 'Carla, sin este episodio', 'Dani, otra versión', 'Eva, sin conexión', 'José (tú), viendo, lleva la sala', 'Marta quiere entrar'}) do
      assert(all:find(part, 1, true), part)
    end
    hit('panel:k1').fn()
    assert(sent[#sent].type == 'admit')
    local before = #sent
    hit('panel:k1:2').fn()
    assert(#sent == before+1 and sent[#sent].type == 'deny')
    screen.draw()
    hit('panel:invite').fn()
    assert(values['clipboard/text'] == current.code and toast() == 'Código copiado')
    mp.set_property = function() end
    values['clipboard/text'] = 'otra cosa'
    hit('panel:invite').fn()
    assert(toast():find(current.code, 1, true))
    view({host='a', knocks={marta}})
    screen.draw()
    assert(not hit('panel:k1') and not hit('room:admit'))
  `)
})
test('Quien no controla la sala conserva lo suyo y nada más', { skip }, () => {
  room(
    `
    S.marks = {intro={from=700, to=800}}
    view({host='a', can=false, lead=false})
    local function same(name, fn)
      local before, talk = #orders, #sent
      S.toast = nil
      fn()
      assert(#orders == before and #sent == talk and not values.pause and not closed(), name)
      assert(toast() == 'Solo Ana controla la reproducción', name)
    end
    for _, key in ipairs({'SPACE', 'n', 'NEXT', 'PREV', 'PLAYPAUSE', 'PAUSE', 'STOP', 'FORWARD', 'REWIND', '[', ']', 'BS', 'PGUP'}) do same(key, keys[key]) end
    same('seek', function() A.seek(10) end)
    same('timeline', function() A.seek_to(10) end)
    same('speed', function() A.speed(1.5) end)
    same('intro', function() marks.skip() end)
    same('line', function() require('dialogue').go({from=3}) end)
    same('list', function() episode.open({id=9}) end)
    assert(S.speed == 1)
    screen.draw()
    assert(not hit('bar:intro'))
    A.volume(5)
    A.mute()
    assert(values.volume == 85 and values.mute)
    keys.q()
    assert(closed())
  `,
    { opts: { next, skipIntro: true, mediaKeys: 'episode' } },
  )
})
test('Elegir un episodio lo pide a la sala y el reproductor espera la respuesta', { skip }, () => {
  room(
    `
    view()
    keys.n()
    assert(sent[#sent].type == 'pick' and sent[#sent].id == 8 and not closed() and not S.open)
    local before = #sent
    keys.n()
    assert(#sent == before)
    tell({type='refused', code='stale', re='media'})
    keys.n()
    assert(#sent == before+1)
    clock = 9
    S.queue[1] = {id=21, label='En cola', title='Otra'}
    keys.n()
    assert(sent[#sent].id == 8 and #S.queue == 1)
    clock = 18
    episode.open({path='D:/video.mkv'})
    assert(sent[#sent].id == 8 and toast() == t('room.onlyLibrary'))
    values.playlist = {{filename='a.mkv'}, {filename='b.mkv'}}
    observed['playlist-count'](nil, 2)
    assert(#S.queue == 1 and toast() == t('room.onlyLibrary') and count('playlist-remove') == 1)
    S.position = 3
    episode.previous()
    assert(sent[#sent].type == 'pick' and sent[#sent].id == 6)
    tell({type='open', id=21})
    assert(S.open.id == 21 and #S.queue == 1 and closed())
    assert(statuses[#statuses].open.id == 21 and statuses[#statuses].pos == 3)
  `,
    {
      opts: {
        next,
        previous: 6,
        episodes: [{ id: 6, label: '6' }, { id: 7, label: '7', now: true }, { ...next }],
      },
    },
  )
})
const shared = `
  local one = {id=20, episode={season=1,episode=9,title='Nubes'}, by='a', name='Ana'}
  local two = {id=21, episode={season=0,episode=2,title='Luces'}, by='me', name='José'}
  view({media=7, queue={one,two}, revision=12, editors='everyone', availability={me={20,21},a={21}}})
`

test('La cola de la sala muestra los autores y las copias, y edita por id y revisión', { skip }, () => {
  room(
    shared +
      `
    panels.open('list')
    assert(shows('Cola de la sala') and shows('Nubes') and shows('Lo añadió Ana') and shows('1/3 con copia'))
    assert(shows('Especial 2') and not shows('Personal'))
    hit('panel:q20:info').fn()
    assert(shows('Sin confirmar') and shows('Tiene el episodio') and shows('sin este episodio'))
    hit('panel:q20:info').fn()
    screen.draw()
    hit('panel:q20:down').fn()
    local move = sent[#sent]
    assert(move.type == 'move' and move.id == 20 and move.index == 1 and move.revision == 12)
    local stale = hit('panel:q20:remove').fn
    view({revision=13, queue={two,one}})
    tell({type='refused',code='stale',re='available'})
    assert(toast() ~= t('room.stale'))
    stale()
    assert(sent[#sent] == move and toast() == t('room.stale'))
    screen.draw()
    hit('panel:q20:remove').fn()
    local remove = sent[#sent]
    assert(remove.type == 'remove' and remove.id == 20 and remove.revision == 13)
    view({queue={two},revision=14})
    screen.draw()
    assert(not hit('panel:q20') and hit('panel:q21'))
    hit('panel:e8:1').fn()
    assert(sent[#sent].type == 'add' and sent[#sent].id == 8)
    tell({type='refused',code='queue-full',re='enqueue'})
    assert(toast() == t('room.queueFull'))
    hit('panel:q21').fn()
    local show = sent[#sent]
    assert(show.type == 'advance' and show.id == 21 and show.revision == 14 and show.after == 7)
    tell({type='refused',code='stale',re='advance'})
    assert(not room.opening() and toast() == t('room.stale'))
    assert(#S.queue == 1 and S.queue[1].title == 'Personal')
    tell({type='over', reason='ended'})
    assert(not S.panel and episode.upcoming().title == 'Personal')
  `,
    { opts: { next, episodes: [next], queue: [{ id: 21, label: '21', title: 'Personal' }] } },
  )
})

test('Editar la cola y controlar el vídeo son permisos distintos', { skip }, () => {
  room(
    shared +
      `
    view({host='a', can=false, lead=false})
    panels.open('list')
    screen.draw()
    hit('panel:e8:1').fn()
    assert(sent[#sent].type == 'add' and hit('panel:q20:down'))
    local before = #sent
    hit('panel:q20').fn()
    assert(#sent == before and toast() == 'Solo Ana controla la reproducción')
    view({editors='host',can=true})
    screen.draw()
    assert(not hit('panel:e8:1') and not hit('panel:q20:down') and hit('panel:q20:info'))
    hit('panel:q20').fn()
    assert(sent[#sent].type == 'advance')
    view({host='me',lost=true})
    screen.draw()
    assert(not hit('panel:e8:1') and not hit('panel:q20:down'))
  `,
    { opts: { next, episodes: [next] } },
  )
})

test(
  'El teclado conserva la acción al mover una fila de la cola y alcanza los botones fuera de pantalla',
  { skip },
  () => {
    room(
      shared +
        `
    mp.get_osd_size = function() return 680,460 end
    local entries = {one,two,{id=22,episode=one.episode,by='a',name='Ana'}}
    view({queue=entries,revision=13})
    panels.open('list')
    for i=1,8 do keys.TAB() end
    assert(hit(S.focus).name == t('list.down'))
    keys.ENTER()
    assert(sent[#sent].type == 'move' and sent[#sent].id == 21)
    table.insert(entries,table.remove(entries,2))
    view({queue=entries,revision=14})
    screen.draw()
    assert(S.focus == 'panel:q21:info')
    local before=#sent
    keys.ENTER()
    assert(#sent == before)
    panels.close()
    for i=4,12 do entries[i]={id=19+i,episode=one.episode,by='a',name='Ana'} end
    view({queue=entries,revision=15})
    panels.open('list')
    keys['Shift+TAB']()
    assert(S.focus == 'panel:close')
    keys['Shift+TAB']()
    play(0.3)
    assert(S.focus == 'panel:e8:1' and hit(S.focus).w > 0)
    keys.ENTER()
    assert(sent[#sent].type == 'add' and sent[#sent].id == 8)
  `,
      { opts: { next, episodes: [next] } },
    )
  },
)

test('Un servidor anterior nunca recibe la cola personal, ni al terminar el vídeo', { skip }, () => {
  room(
    `
    view()
    panels.open('list')
    screen.draw()
    assert(not hit('panel:e8:1') and not shows('Personal'))
    S.position = 1440
    observed['eof-reached'](nil,true)
    clock=12
    screen.draw()
    assert(S.card and not S.card.till and #sent == 1 and #S.queue == 1)
  `,
    {
      opts: {
        next,
        episodes: [next],
        autoNext: false,
        queue: [{ id: 21, label: '21', title: 'Personal' }],
      },
    },
  )
})

test('Al terminar, la cola común sigue los cambios y espera durante cortes y pausas', { skip }, () => {
  room(
    shared +
      `
    S.position = 1440
    observed['eof-reached'](nil,true)
    assert(S.card.till == 8 and shows('Nubes'))
    local advance = hit('card:next').fn
    clock=7
    view({queue={two,one},revision=13})
    advance()
    assert(#sent == 1 and toast() == t('room.stale'))
    assert(S.card.till == 15 and shows('Luces'))
    view({lost=true})
    assert(not S.card.till)
    clock=17
    screen.draw()
    assert(#sent == 1)
    view({lost=false,phase='paused',returning={'a'}})
    assert(not S.card.till and shows('Esperando a Ana'))
    view({phase='playing',returning={}})
    assert(S.card.till == 25)
    clock=26
    screen.draw()
    local m = sent[#sent]
    assert(m.type == 'advance' and m.id == 21 and m.after == 7 and m.revision == 13)
    clock=40
    screen.draw()
    assert(#sent == 2)
  `,
    { opts: { autoNext: false } },
  )
})

test('El fin con adelanto local se ajusta a cambios de velocidad y saltos de la sala', { skip }, () => {
  room(
    shared +
      `
    view({offset=60,endsIn=60})
    S.position=1440
    observed['eof-reached'](nil,true)
    assert(S.card.till == 68)
    clock=2
    view({rate=2,endsIn=29})
    assert(S.card.till == 39)
    clock=5
    current.endsIn=1
    did('seek','a',{position=1438,from=1388})
    assert(S.card.till == 14)
    clock=14
    screen.draw()
    assert(sent[#sent].type == 'advance' and sent[#sent].id == 20)
  `,
  )
})

test('El aviso de un hueco se cierra si la sala pone otro episodio en la cola', { skip }, () => {
  room(
    shared +
      `
    view({queue={},revision=13})
    keys.n()
    assert(S.card.gap)
    local advance = hit('card:next').fn
    view({queue={two},revision=14})
    advance()
    assert(not S.card and #sent == 1)
  `,
    { opts: { next: { ...next, gap: 'Falta el 8' } } },
  )
})

test('La última tarjeta se actualiza aunque se añada o retire toda la cola', { skip }, () => {
  room(
    shared +
      `
    S.position=1440
    observed['eof-reached'](nil,true)
    view({revision=13,queue={}})
    assert(S.card.kind == 'last' and not S.card.till and shows('Fin del episodio'))
    view({revision=14,queue={one}, offset=12, endsIn=12})
    assert(S.card.kind == 'next' and S.card.till == 20 and shows('Esperando a la sala'))
    clock=9
    screen.draw()
    assert(#sent == 1)
    view({lead=false,host='a'})
    assert(not S.card.till)
  `,
  )
})

test(
  'La espera por desconexión identifica a las personas sin fingir que hay una carga',
  { skip },
  () => {
    room(`
    view({phase='paused',returning={'a','b'}})
    assert(shows('En pausa. Esperando a Ana y Beto') and not hit('room:force'))
    view({returning={'b'}})
    assert(shows('En pausa. Esperando a Beto'))
    view({returning={},phase='playing'})
    assert(not shows('En pausa. Esperando'))
  `)
  },
)

test('El desfase es individual incluso sin permiso para mover el vídeo', { skip }, () => {
  for (const language of ['es', 'en'])
    room(
      `
      mp.get_osd_size = function() return 680,460 end
      view({offset=0,media=7,can=false,host='a',lead=false})
      keys.j()
      assert(shows(t('room.offset')))
      for i=1,5 do
        local b = hit('panel:offset:'..i)
        assert(b and b.w > 0 and b.name and b.x+b.w < require('draw').w)
      end
      hit('panel:offset:4').fn()
      hit('panel:offset:5').fn()
      assert(sent[#sent].type == 'offset' and sent[#sent].seconds == 1.1)
      view({offset=0.1})
      assert(shows(B.seconds(1.1)))
      view({offset=1.1})
      hit('panel:offset:1').fn()
      hit('panel:offset:2').fn()
      hit('panel:offset:2').fn()
      assert(sent[#sent].seconds == -0.1)
      hit('panel:offset:3').fn()
      assert(sent[#sent].seconds == 0 and count('seek') == 0 and count('cycle') == 0)
      view({offset=0})
      view({offset=600})
      hit('panel:offset:5').fn()
      assert(sent[#sent].seconds == 600)
      view({offset=600})
      view({offset=-600})
      hit('panel:offset:1').fn()
      assert(sent[#sent].seconds == -600 and #sent == 9)
    `,
      { language },
    )
})

test('Deshacer envía el salto exacto a la sala y sigue disponible desde J', { skip }, () => {
  room(
    shared +
      `
    current.undo=2
    did('seek','a',{position=600,from=5})
    assert(shows('Deshacer salto'))
    hit('bar:undo').fn()
    assert(sent[#sent].type == 'undo' and sent[#sent].media == 7 and sent[#sent].action == 2 and count('seek') == 0)
    current.undo=nil
    did('seek','me',{position=5,from=600})
    screen.draw()
    assert(not hit('bar:undo'))
    current.undo=4
    did('seek','me',{position=700,from=5})
    assert(shows('Deshacer salto'))
    clock=10
    did('pause','a')
    screen.draw()
    assert(not hit('bar:undo'))
    keys.j()
    local undo = hit('panel:undo').fn
    undo()
    assert(sent[#sent].action == 4)
    local before = #sent
    current.undo=6
    did('seek','a',{position=10,from=700})
    undo()
    assert(#sent == before and toast() == t('room.stale'))
    view({can=false,host='a'})
    screen.draw()
    assert(not hit('panel:undo') and not S.undo)
    keys.j()
    view({can=true,undo=7})
    S.position=1440
    observed['eof-reached'](nil,true)
    screen.draw()
    hit('card:undo').fn()
    assert(sent[#sent].action == 7)
    tell({type='refused',code='stale',re='undo'})
    assert(toast() == t('room.stale'))
  `,
  )
})

test('Deshacer respeta el salto mostrado y detiene el avance del último fotograma', { skip }, () => {
  room(
    shared +
      `
    current.undo=2
    did('seek','a',{position=200,from=5})
    screen.draw()
    local undo=hit('bar:undo').fn
    current.undo=3
    did('seek','a',{position=1440,from=200})
    undo()
    assert(#sent == 1 and toast() == t('room.stale') and S.undo.action == 3)
    S.position=1440
    observed['eof-reached'](nil,true)
    clock=7.9
    screen.draw()
    hit('card:undo').fn()
    clock=8.1
    screen.draw()
    assert(#sent == 2 and sent[#sent].type == 'undo' and sent[#sent].action == 3)
    observed['eof-reached'](nil,false)
    assert(not S.card and not S.ended)
  `,
  )
})

test(
  'Un reproductor que aún no recibe su episodio o ya va a cerrarse no avanza la sala',
  { skip },
  () => {
    room(
      `
    keys.n()
    assert(#sent == 1)
    ` +
        shared +
        `
    view({media=8,undo=4})
    clock=4
    keys.n()
    room.undo(4,8)
    assert(#sent == 1)
  `,
      { opts: { next } },
    )
  },
)

test('Dos personas que pulsan «siguiente» a la vez avanzan un solo episodio', { skip }, () => {
  room(
    `
    view()
    did('media', 'a')
    clock = 0.1
    keys.n()
    assert(#sent == 1 and not room.opening())
    clock = 2.1
    keys.n()
    assert(sent[#sent].type == 'pick')
  `,
    { opts: { next } },
  )
  room(
    `
    view({last={n=4, kind='media', by='a', position=0}})
    keys.n()
    assert(#sent == 1)
  `,
    { opts: { next } },
  )
  room(
    `
    view({last={n=4, kind='media', by='me', position=0}})
    keys.n()
    assert(#sent == 2)
  `,
    { opts: { next } },
  )
})
test(
  'Si la sala pasa a un episodio que falta aquí, el reproductor guarda el punto y se cierra',
  { skip },
  () => {
    room(`
    view()
    tell({type='close'})
    assert(closed() and statuses[#statuses].pos == 754 and not statuses[#statuses].open)
  `)
  },
)
test('Un cambio de episodio antes de cargar el vídeo no se pierde', { skip }, () => {
  room(`
    local loaded
    package.loaded.player = nil
    local register = mp.register_event
    mp.register_event = function(name, fn) if name == 'file-loaded' then loaded = fn end; register(name, fn) end
    require 'player'
    S.ready = false
    view()
    tell({type='open', id=12})
    assert(not closed())
    loaded()
    assert(closed() and statuses[#statuses].open.id == 12)

    orders, S.open, S.ready = {}, nil, false
    tell({type='close'})
    assert(not closed())
    loaded()
    assert(closed() and not statuses[#statuses].open)
  `)
})
test('Al terminar solo un reproductor pasa al siguiente', { skip }, () => {
  const opts = { next, autoNext: true }
  room(
    `
    view()
    S.position = 1440
    observed['eof-reached'](nil, true)
    assert(S.card.kind == 'next' and S.card.till == 8 and shows('Reproducir ahora'))
    keys.ESC()
    assert(not S.card.till and not closed())
    view({lead=false})
    view({lead=true})
    assert(not S.card.till)
    S.card.held = nil
    episode.arm()
    clock = 8.1
    screen.draw()
    assert(sent[#sent].type == 'pick' and sent[#sent].id == 8 and not closed())
    assert(shows(t('room.opening')) and not hit('card:next'))
    clock = 20
    screen.draw()
    assert(hit('card:next') and #sent == 2)
  `,
    { opts },
  )
  room(
    `
    view({lead=false, host='a', can=false})
    S.position = 1440
    observed['eof-reached'](nil, true)
    assert(S.card.kind == 'next' and not S.card.till and shows('Lo elige Ana') and not hit('card:next'))
    clock = 60
    screen.draw()
    assert(#sent == 1 and not closed())
    view({can=true, host='me'})
    screen.draw()
    hit('card:next').fn()
    assert(sent[#sent].type == 'pick')
    view({lead=true})
    assert(S.card.till)
    -- As mpv closes, the property goes away, and the episode is still over.
    observed['eof-reached'](nil, nil)
    assert(S.card and S.ended)
    -- Someone goes back to watch the end again.
    S.position = 1200
    observed['eof-reached'](nil, false)
    assert(not S.card and not S.ended)
  `,
    { opts },
  )
  room(`
    view()
    S.position = 1440
    observed['eof-reached'](nil, true)
    assert(not closed() and S.card.kind == 'last' and shows('Fin del episodio'))
    clock = 60
    screen.draw()
    assert(not closed())
    hit('card:back').fn()
    assert(closed())
  `)
})
test('Nada detiene ni repite el vídeo solo para una persona', { skip }, () => {
  room(
    `
    view()
    keys.n()
    assert(S.card.gap and not values.pause and #sent == 1)
    clock = 1
    screen.draw()
    hit('card:cancel').fn()
    assert(not S.card and not values.pause)
    require('dialogue').again()
    assert(toast() == t('room.shared') and count('seek') == 0)
    S.toast = nil
    keys.r()
    assert(toast() == t('room.shared') and not S.compare and not S.panel)
    panels.compare()
    screen.draw()
    assert(S.panel == 'smooth' and not S.compare and count('seek') == 0 and shows(t('room.noCompare')))
    keys.PGUP()
    assert(count('add chapter 1') == 1 and not keys.x and not keys.z)
    keys['.']()
    assert(toast() == t('room.shared') and count('frame-step') == 0)
  `,
    { opts: { next: { ...next, gap: 'Falta el 8' }, keys: { next: 'n', compare: 'r' } } },
  )
})
test('El lector de pantalla dice por qué no se mueve el vídeo', { skip }, () => {
  room(`
    view()
    spoken = {}
    did('play', 'me', {position=754})
    assert(spoken[#spoken] == 'Reproduciendo')
    spoken = {}
    current.phase, current.waiting = 'waiting', {'a', 'b'}
    did('play', 'me')
    assert(#spoken == 0)
    clock = 1
    screen.draw()
    screen.draw()
    assert(#spoken == 1 and spoken[1] == 'Esperando a Ana y Beto…')
    view({waiting={'b'}})
    screen.draw()
    assert(#spoken == 1)
    view({phase='playing', waiting={}, lost=true})
    screen.draw()
    assert(#spoken == 1)
    clock = 3
    screen.draw()
    screen.draw()
    assert(#spoken == 2 and spoken[2] == 'Reconectando con la sala…')
    -- The reason why nothing happens isn't covered by a speed that wasn't applied.
    keys[']']()
    assert(toast() == t('room.offline') and S.speed == 1)
  `)
})
test('Volver desde el final cuenta los segundos del vídeo, no los de la sala', { skip }, () => {
  room(`
    view()
    did('seek', 'b', {from=1460, position=1439})
    assert(toast() == 'Beto retrocedió 1 s')
  `)
})
test('La velocidad es la de la sala y la propia vuelve al salir', { skip }, () => {
  room(
    `
    assert(S.own_speed == 1.25)
    view({rate=1.5})
    observed.speed(nil, 1.55)
    assert(S.speed == 1.5)
    S.save()
    assert(statuses[#statuses].speed == 1.25)
    A.speed(1.8)
    A.speed(1.9)
    view()
    assert(S.speed == 1.9 and #sent == 1 and values.speed == 1)
    expire(0.3)
    assert(#sent == 2 and sent[2].type == 'rate' and sent[2].rate == 1.9)
    clock = 4
    view()
    assert(S.speed == 1.5)
    A.speed(2)
    expire(0.3)
    tell({type='refused', code='forbidden', re='rate'})
    assert(S.speed == 1.5 and toast():find('Solo José', 1, true))
    tell({type='over', reason='ended'})
    assert(S.speed == 1.25 and values.speed == 1.25 and not S.own_speed)
    observed.speed(nil, 2)
    S.save()
    assert(statuses[#statuses].speed == 2)
  `,
    { opts: { speed: 1.25 } },
  )
})
test('Cuando la sala termina, el reproductor sigue solo y sin rastro de ella', { skip }, () => {
  room(`
    view({phase='waiting', waiting={'a'}, knocks={{id='k', name='Marta', color='#fff'}}})
    values.pause = true
    observed.pause(nil, true)
    tell({type='said', from='a', name='Ana', color='#fff', text='hola', mine=false})
    tell({type='said', from='a', name='Ana', color='#fff', react='wow', mine=false})
    keys.y()
    tell({type='over', reason='ended'})
    assert(toast() == 'La sala terminó. Sigues por tu cuenta.' and values.pause == false)
    assert(not S.panel and not chat.on and not chat.shown and not floats.moving())
    expire(2)
    assert(not sections['candy-typing'].on)
    assert(not keys.j and not sections['candy-talk'].on and not keys['1'] and not keys['['])
    clock = 5
    assert(not shows('hola') and not shows('Esperando') and not hit('bar:room') and not hit('bar:chat') and not hit('room:admit'))
    local before = #sent
    tell({type='view', phase='paused', people={}, me='me', host='a', can=false})
    A.pause()
    A.speed(1.5)
    assert(#sent == before and count('cycle') == 1 and values.speed == 1.5)
  `)
  room(`
    view({phase='paused'})
    values.pause = true
    tell({type='over', reason='algo nuevo'})
    assert(toast() == t('room.over.lost') and values.pause)
  `)
})
test('Los nombres y colores de otra persona no rompen la pantalla', { skip }, () => {
  room(`
    local long = '{\\\\pos(0,0)}'..string.rep('Ñandú', 9)
    view({people={me, person('a', long, {color='{\\\\1c&H0&}'}), person('b', '', {color='#000000'}), person('c', '日本のさくら', {color='#FFFFFF'})}})
    view({phase='waiting', waiting={'a', 'b', 'c'}, knocks={{id='k', name=long, color='nada'}}})
    tell({type='said', from='a', name=long, color='zz', text=string.rep('W', 300), mine=false})
    tell({type='said', from='a', name=long, color='zz', react='heart', mine=false})
    clock = 5
    local text = drawn()
    assert(not text:find('{\\\\pos(0,0)}'..'Ñ', 1, true) and not text:find('1c&H0&}', 1, true))
    assert(#room.messages[1].brief == 3)
    chat.show()
    clock = 6
    drawn()
    keys.j()
    drawn()
    for _, back in ipairs({'17171D', 'FFF8FA'}) do
      for _, color in ipairs({'#000000', '#FFFFFF', '#808080', 'x'}) do assert(people.tone(color, back):match('^%x%x%x%x%x%x$')) end
    end
    handlers.room('no es json')
    handlers.room('3')
    tell({type='otra'})
  `)
})
test('Las fotos se ven donde está cada cara y se quitan con ella', { skip }, () => {
  room(`
    local on, reads = {}, 0
    local keep = mp.commandv
    mp.commandv = function(...)
      local a = {...}
      if a[1] == 'overlay-add' then
        assert(a[2] >= 40 and a[2] <= 63 and a[6] >= 0 and a[6]+a[9]*a[10] <= 96*96*4 and a[11] > 0 and a[12] > 0)
        on[a[2]], reads = a, reads+1
      elseif a[1] == 'overlay-remove' then on[a[2]] = nil
      else keep(...) end
    end
    local function size() local n = 0; for _ in pairs(on) do n = n+1 end return n end
    ana.photo, me.photo = 'aa', 'bb'
    view({people={me, ana, beto}})
    S.wake(); drawn()
    assert(size() == 0)
    tell({type='photo', id='aa', file='a.bgra'}); tell({type='photo', id='bb', file='b.bgra'})
    tell({type='photo', id=3}); S.wake(); drawn()
    assert(size() == 2, size())
    -- Nothing is read again while it doesn't move.
    local before = reads
    drawn(); drawn()
    assert(reads == before, 'lecturas')
    clock = 60
    drawn()
    assert(size() == 0, 'con los controles')
    chat.show()
    for i = 1, 30 do said(i%2 == 0 and ana or me, 'Mensaje '..i, {photo=i%2 == 0 and 'aa' or 'bb'}) end
    play(62)
    local cut
    local box = chat.frame()
    point(box.x+box.w/2, box.y+box.h/2)
    for i = 1, 12 do
      chat.wheel(0.3); play(clock+0.5); S.last = -math.huge; drawn()
      local f, k = chat.frame(), require('draw').scale
      for _, a in pairs(on) do
        assert(a[4] >= f.y*k-1 and a[4]+a[12] <= (f.y+f.h)*k+1, a[4]..' '..a[12]..' '..f.y*k..' '..f.h*k)
        cut = cut or a[9] < 96
      end
    end
    assert(cut and size() > 0, 'recorte')
    chat.close(); clock = 200; drawn()
    assert(size() == 0, 'con el chat')
  `)
})
test('Las reacciones elegidas ocupan las teclas y todas se dibujan', { skip }, () => {
  const mine = ['skull', 'laugh', 'eyes', 'cry', 'fire', 'popcorn']
  room(
    `
    view(); screen.draw()
    keys['1']()
    assert(sent[#sent].kind == 'skull')
    play(1)
    -- They also change from the chat, and the window saves them.
    chat.show(); play(2)
    hit('chat:edit').fn(); screen.draw()
    hit('chat:react-popcorn').fn(); screen.draw()
    assert(sent[#sent].kind == 'skull' and shows('Elige el emoji del 6'))
    hit('chat:pick-like').fn(); screen.draw()
    assert(sent[#sent].type == 'reactions' and table.concat(sent[#sent].kinds, ',') == 'skull,laugh,eyes,cry,fire,like')
    hit('chat:pick-skull').fn(); screen.draw()
    assert(table.concat(sent[#sent].kinds, ',') == 'like,laugh,eyes,cry,fire,skull')
    hit('chat:edit').fn(); screen.draw()
    assert(not hit('chat:pick-like'))
    keys['1'](); play(3)
    assert(sent[#sent].kind == 'like')
    for _, kind in ipairs(${luaList(reactions)}) do
      local name = 'room.react.'..kind
      assert(require('emoji').has(kind) and t(name) ~= name, kind)
      said(ana, nil, {react=kind}); said(beto, nil, {react=kind})
      play(clock+1)
      assert(room.messages[#room.messages].react == kind)
    end
    play(clock+4)
    assert(not floats.moving())
  `,
    { opts: { reactions: mine } },
  )
})
