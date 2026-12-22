-- Paneles laterales.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local A = require 'actions'
local tracks = require 'tracks'
local image = require 'image'
local episode = require 'episode'
local marks = require 'marks'
local window = require 'window'
local speech = require 'speech'
local G, cfg = T.G, B.cfg
local M, panels = {}, {}

function M.close()
    if S.panel == 'smooth' then image.stop_compare() end
    S.panel, S.scroll, S.rows, S.sure = nil, 0, nil, nil
    if S.focus and not S.focus:find('^bar') then S.focus = nil end
    S.dirty = true
end
local TITLES = {tracks='Pistas', doubt='Subtítulos', more='Más opciones', smooth='Fluidez', diagnosis='Diagnóstico', help='Atajos de teclado',
    list='Episodios', marks='Apertura'}
function M.open(name)
    local same = S.panel == name
    M.close()
    if not same then
        S.panel = name
        speech.tell(TITLES[name])
    end
    S.wake()
end
function M.compare()
    if not S.compare then M.close(); image.open_compare() end
end
function M.draw() panels[S.panel]() end
local function list(a, rows, foot) W.list(a, TITLES[S.panel], rows, M.close, foot) end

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
        rows[#rows+1] = W.row('panel:doubt', 'Probar las pistas sin nombre', function() M.open('doubt') end, {icon=G.help, arrow=true})
    end
    rows[#rows+1] = W.row('panel:add', 'Añadir archivo externo', A.add_subtitle, {icon=G.add})
    sync_rows(rows)
    list(330, rows, function(x, y, a)
        W.checkbox('panel:remember', x+18, y, a-40, 'Recordar para esta serie', S.remember, A.toggle_remember)
    end)
end
function panels.doubt()
    local found = tracks.ambiguous()
    if #found == 0 then S.panel = 'tracks'; return end
    local C = T.C
    local a, x, y = 384, D.w-412, 26
    W.box(x, y, a, 134+#found*66+58)
    W.header(x, y, a, 'Subtítulos', M.close)
    D.label(x+24, y+72, 'Hay '..#found..' pistas en '..(tracks.NAMES[tracks.language(found[1])] or 'el mismo idioma'):lower()..' sin descripción.', 16, C.dim, 4, T.TEXT)
    D.label(x+24, y+94, 'Prueba cuál incluye los diálogos.', 16, C.dim, 4, T.TEXT)
    local cy, current = y+118, 1
    for i, t in ipairs(found) do
        local on = t.selected
        if on then current = i; D.rounded(x+12, cy, a-24, 58, 8, C.accent, 205) end
        D.label(x+24, cy+19, (tracks.NAMES[tracks.language(t)] or 'Subtítulos')..'  ·  Pista '..i, 17, C.fg, 4)
        D.label(x+24, cy+40, B.cut(t.external and B.filename(t['external-filename'] or t.title or '') or (t.codec or '')..' · n.º '..t.id, 24), 14, C.dim, 4, T.TEXT)
        W.button('panel:try'..i, x+a-142, cy+12, 118, 34, on and 'En prueba' or 'Probar pista',
            function() mp.set_property('sid', tostring(t.id)) end,
            {size=15, fill=on and C.accent or C.soft, color=on and C.on or C.fg, icon=on and G.cc or G.play, width=on and 92 or 104,
                name=(on and 'En prueba, pista ' or 'Probar pista ')..i})
        cy = cy+66
    end
    D.rect(x+24, cy+4, a-48, 1, C.edge)
    W.checkbox('panel:remember', x+18, cy+35, 176, S.remember and 'Para toda la serie' or 'Solo este episodio', S.remember, A.toggle_remember)
    W.button('panel:use', x+a-154, cy+17, 130, 36, 'Usar pista '..current, function() A.pick(found[current]); M.close() end,
        {size=16, fill=C.solid, color=C.solid_fg, icon=G.check, width=106})
end
function panels.more()
    local rows = {}
    local function add(id, icon, text, fn, keep)
        rows[#rows+1] = W.row('panel:'..id, text, function() if not keep then M.close() end; fn() end, {h=42, icon=icon, arrow=true})
    end
    add('image', G.moon, 'Imagen  ·  '..(image.on() and 'Fluido' or 'Original'), image.open_compare)
    if episode.upcoming() then add('next', G.next, 'Siguiente episodio', episode.next) end
    if #S.queue > 0 or #(cfg.episodes or {}) > 1 then add('list', G.list, 'Episodios y cola', function() M.open('list') end) end
    add('full', G.full, S.fullscreen and 'Salir de pantalla completa' or 'Pantalla completa', window.fullscreen)
    add('float', G.float, 'Ventana flotante', window.float)
    add('speed', G.speed, 'Velocidad  ·  '..string.format('%g×', S.speed), A.speed, true)
    add('marks', G.cut, 'Marcar la apertura', function() M.open('marks') end)
    add('shot', G.camera, 'Guardar fotograma', A.capture)
    add('defect', G.flag, 'Marcar un defecto de imagen', A.defect)
    add('diag', G.chart, 'Diagnóstico', function() M.open('diagnosis') end)
    add('help', G.help, 'Atajos de teclado', function() M.open('help') end)
    list(326, rows)
end
function panels.smooth()
    local compare = S.compare
    if not compare then S.panel = nil; return end
    local C = T.C
    local a, x, y = 340, D.w-368, 26
    local on = image.on()
    W.box(x, y, a, 262)
    W.header(x, y, a, 'Fluidez', M.close)
    D.label(x+24, y+76, 'Compara la misma escena', 18, C.fg, 4)
    D.label(x+24, y+101, B.clock(compare.a)..' – '..B.clock(compare.b)..'   ·   '..math.floor(compare.b-compare.a+0.5)..' segundos', 16, C.dim, 4, T.TEXT)
    W.button('panel:original', x+24, y+122, 142, 38, 'Original', function() image.replay(false) end, {fill=not on and C.accent or C.soft, color=not on and C.on or C.fg})
    W.button('panel:fluid', x+174, y+122, 142, 38, 'Fluido', function() image.replay(true) end,
        {fill=on and C.accent or C.soft, color=on and C.on or C.fg, icon=G.moon, width=76})
    W.button('panel:again', x+24, y+168, 292, 38, 'Repetir fragmento', function() image.replay() end, {fill=C.soft, icon=G.retry, width=160})
    W.checkbox('panel:remember', x+18, y+232, a-40, 'Recordar para esta serie', S.remember, A.toggle_remember)
end
function panels.diagnosis()
    local video = tracks.selected('video') or {}
    local function fps(name)
        local v = mp.get_property_number(name)
        return v and v > 0 and (string.format('%.3f', v):gsub('%.', ',')) or nil
    end
    local function count(name) return tostring(mp.get_property_number(name) or 'Sin datos') end
    local on, sync = image.on(), mp.get_property_bool('display-sync-active', false)
    local display, source = fps('display-fps'), fps('container-fps')
    local hwdec = mp.get_property('hwdec-current') or 'no'
    local rows = {
        W.fact('Fuente', string.format('%d × %d · %s', mp.get_property_number('width', 0), mp.get_property_number('height', 0), video.codec or 'Sin datos')),
        W.fact('Frecuencia del vídeo', source and source..' fps' or 'Sin datos'),
        W.fact('Frecuencia de la pantalla', display and display..' Hz' or 'Sin datos'),
        W.fact('Descodificación', hwdec ~= 'no' and 'GPU · '..hwdec or 'CPU'),
        W.divider,
        W.fact('Modo solicitado', image.wanted and 'Fluido' or 'Original'),
        W.fact('Modo activo', on and (sync and 'Fluido · mpv' or 'Fluido · En espera') or 'Original'),
        W.fact('Sincronía con la pantalla', sync and 'Activa' or 'Inactiva'),
        W.divider,
        W.fact('Perdidos al presentar', count('frame-drop-count')),
        W.fact('Perdidos al descodificar', count('decoder-frame-drop-count')),
        W.fact('Fuera de tiempo', count('mistimed-frame-count')),
        W.fact('Imágenes distintas por segundo', 'Sin medir'),
    }
    if B.session.remote then
        rows[#rows+1] = W.divider
        rows[#rows+1] = W.fact('Leído por adelantado', math.floor(mp.get_property_number('demuxer-cache-duration', 0))..' s')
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
-- Apertura de este archivo. Otra versión del mismo episodio conserva la suya.
function panels.marks()
    local r, own = marks.range()
    local rows = {}
    if r then
        for _, e in ipairs({{'from', 'Empieza'}, {'to', 'Termina'}}) do
            rows[#rows+1] = W.stepper('panel:'..e[1], e[2], B.clock(r[e[1]]), function(d) marks.set(e[1], r[e[1]]+d) end,
                {w=62, text='Aquí', name=e[2]..' en este momento', fn=function() marks.set(e[1], S.position) end})
        end
        rows[#rows+1] = W.divider
        rows[#rows+1] = W.row('panel:try', 'Probar el salto', function() A.seek_to(r.from) end, {icon=G.play})
        rows[#rows+1] = W.row('panel:clear', 'Borrar la marca', marks.clear, {icon=G.close})
    else
        rows[#rows+1] = W.row('panel:start', 'La apertura empieza aquí', function() marks.set('from', S.position) end, {icon=G.cut, h=50, note='Después puedes ajustar el final'})
        rows[#rows+1] = W.row('panel:end', 'La apertura termina aquí', function() marks.set('to', S.position) end, {icon=G.cut, h=50, note='Se cuenta minuto y medio hacia atrás'})
    end
    if own and marks.has_chapter() then
        rows[#rows+1] = W.row('panel:chapters', 'Usar la de los capítulos', marks.reset, {icon=G.undo})
    end
    list(340, rows, function(x, y) D.label(x+24, y, own and 'Fijada para este archivo' or r and 'Según los capítulos del archivo' or 'Sin marca en este archivo', 15, T.C.dim, 4, T.TEXT) end)
end
-- Lista lateral: la cola y los episodios de la temporada
local function list_rows()
    local rows, current = {}, nil
    if #S.queue > 0 then
        rows[1] = W.section('En cola', G.queue)
        for i, item in ipairs(S.queue) do
            local buttons = {}
            if i > 1 then buttons[1] = {icon=G.up, name='Subir en la cola', fn=function() episode.move(i, -1) end} end
            if i < #S.queue then buttons[#buttons+1] = {icon=G.down, name='Bajar en la cola', fn=function() episode.move(i, 1) end} end
            buttons[#buttons+1] = {icon=G.close, name='Quitar de la cola', size=10, fn=function() episode.unqueue(i) end}
            rows[#rows+1] = W.row('panel:q'..i, item.label, function()
                table.remove(S.queue, i)
                episode.open({id=item.id, path=item.path})
            end, {h=50, note=item.title ~= '' and item.title or 'Archivo', buttons=buttons, within='panel:q'..i..':'})
        end
        rows[#rows+1] = W.divider
    end
    if #(cfg.episodes or {}) > 0 then rows[#rows+1] = W.section(B.cut(B.session.title, 34), G.list) end
    for _, e in ipairs(cfg.episodes or {}) do
        local id = 'panel:e'..e.id
        if e.now then current = #rows+1 end
        local state = e.now and 'Reproduciendo' or e.missing and 'Sin archivo' or e.note
        rows[#rows+1] = W.row(id, e.label, function()
            if e.now then return M.close() end
            if e.missing then return S.say('Este episodio no está disponible ahora mismo') end
            episode.open({id=e.id})
        end, {h=50, on=e.now, note=state, within=id..':', buttons=not e.now and not e.missing and {{icon=G.add, name='Añadir a la cola', fn=function()
            episode.enqueue({id=e.id, label=e.label, title=B.session.title})
            S.say(e.label..' en la cola')
        end}} or nil})
    end
    if #rows == 0 then rows[1] = W.fact('No hay más episodios en esta temporada', '') end
    return rows, current
end
function panels.list()
    if not S.rows then
        local first = S.scroll == 0
        local current
        S.rows, current = list_rows()
        -- Al abrirla se ve el episodio actual con el anterior encima
        if first and current and #S.queue == 0 then S.scroll = math.max(0, current-3) end
    end
    list(380, S.rows)
end
return M
