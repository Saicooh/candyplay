import { test } from 'node:test'
import { run, skip } from './lua.mjs'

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
  local statuses, spoken = {}, {}
  B.session.announce = true
  B.write = function(name, data)
    if name == 'status.json' then statuses[#statuses+1] = data elseif name == 'title.json' then spoken[#spoken+1] = data end
  end
  B.session.title, B.session.label = 'Serie', 'T1 · Episodio 7'
  require 'player'
  local room, screen, panels, W, A = require 'room', require 'screen', require 'panels', require 'widgets', require 'actions'
  local episode, marks, chat, company = require 'episode', require 'marks', require 'chat', require 'room_screen'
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
  local function drawn()
    screen.draw()
    for _, o in ipairs(layers) do if not o.hidden then return o.data or '' end end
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
test('Las reacciones se limitan y nunca se pisan', { skip }, () => {
  const script = (still) => `
    B.cfg.reducedMotion = ${still}
    view()
    for i = 1, 7 do keys['1']() end
    local n = 0
    for _, m in ipairs(sent) do if m.type == 'react' then n = n+1; assert(m.kind == 'heart') end end
    assert(n == 5 and toast() == t('room.slow'))
    clock = 1.1
    keys['6']()
    assert(sent[#sent].kind == 'clap')
    tell({type='said', from='a', name='Ana', color='#fff', react='poop', mine=false})
    assert(#room.reactions == 0)
    for i = 1, 5 do tell({type='said', from='a', name='Ana', color='#FF7AA8', react='fire', mine=false}) end
    local seen, D, first = 0, require 'draw', nil
    local glyph = D.glyph
    local spots
    D.glyph = function(x, y, code, size, ...)
      if size == 24 then spots[#spots+1] = {x=x, y=y} end
      return glyph(x, y, code, size, ...)
    end
    S.last = -math.huge
    for i = 0, 100 do
      clock, spots = 2+i*0.05, {}
      screen.draw()
      seen = math.max(seen, #spots)
      for a = 1, #spots do
        for b = a+1, #spots do assert(math.abs(spots[a].x-spots[b].x) > 60 or math.abs(spots[a].y-spots[b].y) > 36) end
      end
      if spots[1] and not first then first = spots[1] end
      if ${still} and i == 10 then assert(spots[1].x == first.x and spots[1].y == first.y) end
      if not ${still} and i == 10 then assert(spots[1].y < first.y-20) end
    end
    assert(seen >= 3 and #room.reactions == 0)
    for i = 1, 40 do tell({type='said', from='a', name='Ana', color='#fff', react='wow', mine=false}) end
    screen.draw()
    assert(#room.reactions <= 16)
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
    assert(not chat.on and not sections['candy-typing'].on)

    keys.y()
    values['clipboard/text'] = string.rep('ñ', 290)..'\\nuno\\tdos y muchas palabras de más'
    press('Ctrl+v')
    press('ENTER')
    assert(B.length(sent[#sent].text) == 300 and not sent[#sent].text:find('%c'))
    keys.y()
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
    press('ESC')
    keys.y()
    assert(not shows('hola'))
    press('PLAYPAUSE')
    assert(chat.on and count('cycle') == 1)
    view({can=false, host='a'})
    press('PLAYPAUSE')
    assert(count('cycle') == 1)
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
    assert(not chat.on and sent[#sent].text == 'x')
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
    assert(sent[#sent].text == 'casi termino' and not chat.on)
  `,
    { opts: { draft: 'casi termino' } },
  )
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
test('Los mensajes caben, se van solos y quedan en el panel', { skip }, () => {
  room(`
    view()
    clock = 1
    tell({type='said', from='a', name='Ana', color='#FF7AA8', text='{\\\\an5\\\\fs90}hola\\\\N'..string.rep('palabra ', 40), mine=false})
    assert(not drawn():find('\\\\fs90', 1, true) and not drawn():find('\\\\N', 1, true))
    assert(#room.messages[1].lines == 3 and room.messages[1].lines[3]:match('…$') and room.messages[1].longest <= 341)
    assert(spoken[#spoken]:find('Ana: ', 1, true))
    for i = 1, 6 do tell({type='said', from='b', name='Beto', color='x', text='mensaje '..i, mine=false}) end
    clock = 2
    assert(shows('mensaje 6') and shows('mensaje 3') and not shows('mensaje 2'))
    clock = 9
    assert(not shows('mensaje 6'))
    keys.j()
    screen.draw()
    local text = drawn()
    assert(text:find('mensaje 6', 1, true) and not text:find('mensaje 2', 1, true))
    S.focus = 'panel:earlier'
    screen.draw()
    hit('panel:earlier').fn()
    clock = 12
    for i = 7, 40 do tell({type='said', from='b', name='Beto', color='#fff', text='mensaje '..i, mine=true}) end
    clock = 13
    screen.draw()
    clock = 14
    assert(shows('mensaje 40') and not shows('mensaje 7'))
    keys.WHEEL_UP()
    local place = S.scroll
    tell({type='said', from='b', name='Beto', color='#fff', text='mensaje 41', mine=true})
    clock = 15
    screen.draw()
    clock = 16
    assert(S.scroll == place and not shows('mensaje 41'))
    local rows = 0
    for _, r in ipairs(S.rows) do if (r.id or ''):match('^panel:m') then rows = rows+1 end end
    assert(rows == 42)
    for i = 1, 150 do tell({type='said', from='b', name='Beto', color='#fff', text='n'..i, mine=true}) end
    assert(#room.messages == 100)
  `)
})
test('El siguiente reproductor recuerda la conversación sin volver a anunciarla', { skip }, () => {
  room(`
    tell({type='said', from='a', name='Ana', color='#FF7AA8', text='hola', mine=false, old=true})
    view()
    clock = 1
    assert(#room.messages == 1 and #spoken == 0 and not shows('hola') and not company.lively())
    keys.j()
    screen.draw()
    assert(shows('hola'))
  `)
})
test('El panel muestra a las personas, copia la invitación y atiende la puerta', { skip }, () => {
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
    hit('panel:react-laugh').fn()
    assert(sent[#sent].kind == 'laugh')
    hit('panel:invite').fn()
    assert(values['clipboard/text'] == current.link and toast() == 'Invitación copiada')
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
    assert(sent[#sent].id == 21 and #S.queue == 1)
    clock = 18
    episode.open({path='D:/video.mkv'})
    assert(sent[#sent].id == 21 and toast() == t('room.onlyLibrary'))
    values.playlist = {{filename='a.mkv'}, {filename='b.mkv'}}
    observed['playlist-count'](nil, 2)
    assert(#S.queue == 1 and toast() == t('room.onlyLibrary') and count('playlist-remove') == 1)
    S.position = 3
    episode.previous()
    assert(sent[#sent].type == 'pick' and sent[#sent].id == 6)
    tell({type='open', id=21})
    assert(S.open.id == 21 and #S.queue == 0 and closed())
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
    keys.j()
    keys.y()
    tell({type='over', reason='ended'})
    assert(toast() == 'La sala terminó. Sigues por tu cuenta.' and values.pause == false)
    assert(not S.panel and not chat.on)
    expire(2)
    assert(not sections['candy-typing'].on)
    assert(not keys.j and not sections['candy-talk'].on and not keys['1'] and not keys['['])
    clock = 5
    assert(not shows('hola') and not shows('Esperando') and not hit('bar:room') and not hit('room:admit'))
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
    assert(#room.messages[1].lines == 3)
    keys.j()
    clock = 6
    drawn()
    for _, back in ipairs({'17171D', 'FFF8FA'}) do
      for _, color in ipairs({'#000000', '#FFFFFF', '#808080', 'x'}) do assert(company.tone(color, back):match('^%x%x%x%x%x%x$')) end
    end
    handlers.room('no es json')
    handlers.room('3')
    tell({type='otra'})
  `)
})
