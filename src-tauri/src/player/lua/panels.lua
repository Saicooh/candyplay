-- Paneles laterales.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local A = require 'actions'
local tracks = require 'tracks'
local image = require 'image'
local lossless = require 'lossless'
local fps = require 'fps'
local tune = require 'tune'
local scaler = require 'scaler'
local episode = require 'episode'
local window = require 'window'
local speech = require 'speech'
local lines = require 'panel_lines'
local G, cfg = T.G, B.cfg
local M, panels = {}, {}

function M.close()
    if S.panel == 'smooth' then image.stop_compare() elseif S.panel == 'lines' then lines.stop() end
    S.panel, S.scroll, S.rows, S.sure = nil, 0, nil, nil
    S.focus, S.follow, S.parent, S.keyboard = nil, nil, nil, nil
    S.dirty = true
end
local TITLES = {tracks='Pistas', doubt='Subtítulos', more='Más opciones', speed='Velocidad', smooth='Fluidez', diagnosis='Diagnóstico', help='Atajos de teclado',
    list='Episodios', marks='Introducción y créditos', lines='Buscar una frase', scale='Escalado', tune='Opciones de escalado', lsfg='Lossless Scaling'}
function M.open(name)
    local same, keyboard = S.panel == name, S.focus ~= nil
    M.close()
    if not same then
        S.keyboard = keyboard -- Para devolver el foco al botón de la barra
        S.opened_at = B.now()
        S.panel = name
        if name == 'lines' then lines.start() elseif name == 'smooth' then image.open_compare() end
        speech.tell(TITLES[name])
    end
    S.wake()
end
-- Volver al menú conserva la posición, incluso si la opción estaba al final de la lista.
local function submenu(name)
    return function()
        local parent, scroll, focus, up = S.panel, S.scroll, S.focus, S.parent
        M.open(name)
        S.parent = function()
            M.open(parent)
            S.scroll, S.focus, S.parent = scroll, focus, up
        end
    end
end
M.submenu = submenu
function M.compare()
    if not S.compare then M.close(); image.open_compare() end
end
function M.draw() panels[S.panel]() end
local function list(a, rows, foot, top) W.list(a, TITLES[S.panel], rows, M.close, foot, top) end
M.list = list

local function sync_rows(rows)
    if mp.get_property('sid') == 'no' then return end
    rows[#rows+1] = W.divider
    rows[#rows+1] = W.stepper('panel:sync', 'Sincronía', B.seconds(S.delay), function(d) A.delay(S.delay+d*0.1) end)
    local group = B.session.group
    if S.new_delay and not S.new_delay.shared and group ~= '' then
        -- Afecta a otros episodios, así que se confirma con una segunda pulsación
        rows[#rows+1] = W.row('panel:shared', S.sure and 'Confirmar para '..group or 'Usar en todo '..group, function()
            if S.sure then A.delay(S.delay, true); S.say('Sincronía guardada para '..group..' en esta serie', 2.5) end
            S.sure, S.rows = not S.sure, nil
        end, {icon=G.check, note='Los demás archivos de este grupo en la serie', h=50})
    end
end
function panels.tracks()
    local rows = {W.section('Audio', G.volume)}
    for _, t in ipairs(tracks.list('audio')) do
        rows[#rows+1] = W.row('panel:a'..t.id, tracks.label(t), function() A.pick(t) end, {on=t.selected})
    end
    if #rows == 1 then rows[2] = W.fact('Este vídeo no tiene audio', '') end
    rows[#rows+1] = W.divider
    rows[#rows+1] = W.section('Subtítulos', G.cc)
    local doubts = {}
    for i, t in ipairs(tracks.ambiguous()) do doubts[t.id] = i end
    for _, t in ipairs(tracks.list('sub')) do
        local text = tracks.label(t)
        if doubts[t.id] and (t.title or '') == '' then text = text..' · Pista '..doubts[t.id] end
        rows[#rows+1] = W.row('panel:s'..t.id, text, function() A.pick(t) end, {on=t.selected})
    end
    rows[#rows+1] = W.row('panel:off', 'Desactivados', A.subs_off, {on=mp.get_property('sid') == 'no'})
    if next(doubts) then
        rows[#rows+1] = W.row('panel:doubt', 'Probar las pistas sin nombre', submenu('doubt'), {icon=G.help, arrow=true})
    end
    rows[#rows+1] = W.row('panel:add', 'Añadir archivo externo', A.add_subtitle, {icon=G.add})
    sync_rows(rows)
    list(356, rows, function(x, y, a)
        W.checkbox('panel:remember', x+18, y, a-40, 'Recordar para esta serie', S.remember, A.toggle_remember)
    end)
end
function panels.doubt()
    local found = tracks.ambiguous()
    if #found == 0 then M.open('tracks'); return end
    local rows, current = {}, 1
    local language = tracks.NAMES[tracks.language(found[1])]
    for i, t in ipairs(found) do
        if t.selected then current = i end
        local detail = t.external and B.filename(t['external-filename'] or t.title or '') or (t.codec or '')..' · n.º '..t.id
        rows[i] = W.row('panel:try'..i, (language or 'Subtítulos')..'  ·  Pista '..i, function()
            mp.set_property('sid', tostring(t.id))
        end, {note=(t.selected and 'En prueba' or 'Probar pista')..'  ·  '..detail, h=50, icon=t.selected and G.cc or G.play, on=t.selected})
    end
    -- En ventanas muy bajas el sitio es para las pistas
    local top = D.h > 420 and {h=48, draw=function(x, y)
        D.label(x+24, y+14, 'Hay '..#found..' pistas en '..(language or 'el mismo idioma'):lower()..' sin descripción.', 16, T.C.dim, 4, T.TEXT)
        D.label(x+24, y+36, 'Prueba cuál incluye los diálogos.', 16, T.C.dim, 4, T.TEXT)
    end} or nil
    list(384, rows, function(x, y, a)
        W.checkbox('panel:remember', x+18, y, 176, 'Para toda la serie', S.remember, A.toggle_remember)
        W.button('panel:use', x+a-154, y-18, 130, 36, 'Usar pista '..current,
            function() A.pick(found[current]); M.close() end,
            {size=16, fill=T.C.solid, color=T.C.solid_fg, icon=G.check, width=106})
    end, top)
end
-- Las seis velocidades caben incluso si la ventana mide 360 px de alto.
function panels.speed()
    local x, y, width, C = D.w-344, 26, 316, T.C
    W.box(x, y, width, 160)
    W.header(x, y, width, TITLES.speed, M.close)
    for i, value in ipairs({0.75, 1, 1.25, 1.5, 1.75, 2}) do
        local on = S.speed == value
        local text = B.rate(value)
        W.button('panel:rate'..i, x+20+94*((i-1)%3), y+60+44*math.floor((i-1)/3), 88, 36, text, function()
            M.close()
            A.speed(value)
        end, {fill=on and C.accent or C.soft, color=on and C.on or C.fg, name=text..(on and ', seleccionada' or '')})
        W.hits[#W.hits].order = i
    end
end
function panels.more()
    local rows = {}
    local function add(id, icon, text, fn)
        local nested = type(fn) == 'string'
        local action = nested and submenu(fn) or function() M.close(); fn() end
        rows[#rows+1] = W.row('panel:'..id, text, action, {h=42, icon=icon, arrow=nested})
    end
    if episode.upcoming() then add('next', G.next, 'Siguiente episodio', episode.next) end
    if #S.queue > 0 or #(cfg.episodes or {}) > 1 then add('list', G.list, 'Episodios y cola', 'list') end
    add('speed', G.speed, 'Velocidad  ·  '..B.rate(S.speed), 'speed')
    add('full', G.full, S.fullscreen and 'Salir de pantalla completa' or 'Pantalla completa', window.fullscreen)
    add('float', G.float, 'Ventana flotante', window.float)
    rows[#rows+1] = W.divider
    add('lines', G.search, 'Buscar una frase', 'lines')
    add('marks', G.cut, 'Introducción y créditos', 'marks')
    add('shot', G.camera, 'Guardar fotograma', A.capture)
    rows[#rows+1] = W.divider
    add('image', G.moon, 'Fluidez  ·  '..(image.on() and 'Fluido' or 'Original'), 'smooth')
    add('scale', G.scale, 'Escalado  ·  '..scaler.NAMES[scaler.wanted], 'scale')
    rows[#rows+1] = W.row('panel:fps', 'Mostrar FPS', fps.toggle, {h=42, icon=G.screen, on=S.fps, switch=true})
    add('defect', G.flag, 'Marcar un defecto de imagen', A.defect)
    add('diag', G.chart, 'Diagnóstico', 'diagnosis')
    add('help', G.help, 'Atajos de teclado', 'help')
    list(326, rows)
end
function panels.smooth()
    local compare = S.compare
    if not compare then S.panel = nil; return end
    local C = T.C
    local a, x, y = 340, D.w-368, 26
    local on = image.on()
    -- Los modelos de Lossless Scaling se comparan con la misma escena, si caben
    local options = lossless.available and 46 or 0
    local models = lossless.available and D.h > 420 and 46 or 0
    W.box(x, y, a, 262+options+models)
    W.header(x, y, a, 'Fluidez', M.close)
    D.label(x+24, y+76, 'Compara la misma escena', 18, C.fg, 4)
    D.label(x+24, y+101, B.clock(compare.a)..' – '..B.clock(compare.b)..'   ·   '..math.floor(compare.b-compare.a+0.5)..' segundos', 16, C.dim, 4, T.TEXT)
    W.button('panel:original', x+24, y+122, 142, 38, 'Original', function() image.replay(false) end, {fill=not on and C.accent or C.soft, color=not on and C.on or C.fg})
    W.button('panel:fluid', x+174, y+122, 142, 38, 'Fluido', function() image.replay(true) end,
        {fill=on and C.accent or C.soft, color=on and C.on or C.fg, icon=G.moon, width=76})
    W.button('panel:again', x+24, y+168, 292, 38, 'Repetir fragmento', function() image.replay() end, {fill=C.soft, icon=G.retry, width=160})
    if models > 0 then
        -- El que se está usando de verdad, que puede no ser el elegido
        local using = lossless.on() and lossless.model()
        for i, choice in ipairs(tune.list('lsfg')[1].choices) do
            local chosen = choice[2] == using
            W.button('panel:model'..i, x+24+99*(i-1), y+214, 94, 38, choice[2]:gsub('LSFG 3.1 ', '3.1 '), function()
                tune.set('lsfg', 'model', choice[1])
                lossless.retune()
                image.replay(true)
                if not lossless.on() then S.say('Con este vídeo solo funciona la interpolación de mpv', 4) end
            end, {size=15, fill=chosen and C.accent or C.soft, color=chosen and C.on or C.fg, name=choice[2]..(chosen and ', seleccionado' or '')})
        end
    end
    if options > 0 then
        W.button('panel:lsfg', x+24, y+214+models, 292, 38, 'Opciones de Lossless Scaling', submenu('lsfg'), {fill=C.soft, icon=G.sliders, width=246})
    end
    W.checkbox('panel:remember', x+18, y+232+options+models, a-40, 'Recordar para esta serie', S.remember, A.toggle_remember)
end
function panels.diagnosis()
    local video = tracks.selected('video') or {}
    local function rate(name)
        local v = mp.get_property_number(name)
        return v and v > 0 and (string.format('%.3f', v):gsub('%.', ',')) or nil
    end
    local function count(name) return tostring(mp.get_property_number(name) or 'Sin datos') end
    local on, sync = image.on(), mp.get_property_bool('display-sync-active', false)
    local display, source = rate('display-fps'), rate('container-fps')
    local hwdec = mp.get_property('hwdec-current') or 'no'
    local rows = {
        W.fact('Fuente', string.format('%d × %d · %s', mp.get_property_number('width', 0), mp.get_property_number('height', 0), video.codec or 'Sin datos')),
        W.fact('Frecuencia del vídeo', source and source..' fps' or 'Sin datos'),
        W.fact('Frecuencia de la pantalla', display and display..' Hz' or 'Sin datos'),
        W.fact('Descodificación', hwdec ~= 'no' and 'GPU · '..hwdec or 'CPU'),
        W.divider,
        W.fact('Modo solicitado', image.wanted and 'Fluido' or 'Original'),
        W.fact('Modo activo', on and (sync and 'Fluido · '..(lossless.on() and lossless.model() or 'mpv') or 'Fluido · En espera') or 'Original'),
        W.fact('Sincronía con la pantalla', sync and 'Activa' or 'Inactiva'),
        W.fact('Escalado', scaler.NAMES[scaler.wanted]..(scaler.active() ~= scaler.wanted and ' · Sin efecto' or '')),
        W.fact('Tarjeta gráfica por imagen', (string.format('%.1f ms', (scaler.cost())):gsub('%.', ','))..(lossless.on() and ' + Lossless Scaling' or '')),
        W.divider,
        W.fact('Perdidos al presentar', count('frame-drop-count')),
        W.fact('Perdidos al descodificar', count('decoder-frame-drop-count')),
        W.fact('Fuera de tiempo', count('mistimed-frame-count')),
        W.fact('Imágenes distintas por segundo', lossless.on() and lossless.rate and string.format('%.0f', lossless.rate) or 'Sin medir'),
    }
    if B.session.remote then
        rows[#rows+1] = W.divider
        rows[#rows+1] = W.fact('Leído por adelantado', math.floor(mp.get_property_number('demuxer-cache-duration', 0))..' s')
    end
    for i, row in ipairs(rows) do
        if row ~= W.divider then row.id = 'panel:metric'..i end
    end
    list(410, rows)
end
function panels.help()
    if not S.rows then
        S.rows = {}
        for i, item in ipairs(cfg.help or {}) do S.rows[i] = W.fact(item[2], B.keyname(cfg.keys[item[1]]), 'panel:h'..i) end
        S.rows[#S.rows+1] = W.divider
        for i, item in ipairs({{'Recorrer los controles', 'Tab'}, {'Más opciones', 'Botón derecho'}, {'Cerrar el panel o volver', 'Esc'}}) do
            S.rows[#S.rows+1] = W.fact(item[1], item[2], 'panel:hh'..i)
        end
    end
    list(410, S.rows)
end
-- Los paneles más largos tienen su propio archivo
for name, draw in pairs({marks=require 'panel_marks', list=require 'panel_list', scale=require 'panel_scale', lines=lines.draw,
    tune=require 'panel_tune'.scaler, lsfg=require 'panel_tune'.lossless}) do
    panels[name] = function() draw(M) end
end
return M
