-- Compone lo que se ve sobre el vídeo y decide cuándo hace falta volver a dibujarlo.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local bar = require 'bar'
local cards = require 'cards'
local panels = require 'panels'
local episode = require 'episode'
local marks = require 'marks'
local timeline = require 'timeline'
local thumbs = require 'thumbs'
local window = require 'window'
local G, cfg, session, now = T.G, B.cfg, B.session, B.now
local M = {}
local overlay = mp.create_osd_overlay('ass-events')
local shown, shown_w, shown_h = '', nil, nil

-- Dentro de los controles, arrastrar no mueve la ventana
local areas = {}
local function area(name, on, x, y, a, b)
    local k = D.scale
    local key = on and string.format('%d,%d,%d,%d', x*k, y*k, (x+a)*k, (y+b)*k) or ''
    if areas[name] == key then return end
    areas[name] = key
    if on then mp.set_mouse_area(x*k, y*k, (x+a)*k, (y+b)*k, name)
    else mp.set_mouse_area(0, 0, 0, 0, name) end
end
local subtitle_pos = 100
local function lift_subtitles(visible)
    local lift = visible and (T.skin.bar and 108 or 104) or 0
    local target = math.floor(100-lift/D.h*100)
    if target ~= subtitle_pos then
        mp.set_property_number('sub-pos', target)
        subtitle_pos = target
    end
end
local function shade()
    -- Franjas de píxeles enteros, para que no se noten las uniones
    local w, h = D.w, D.h
    local band = math.max(1, math.floor(3*D.scale+0.5))/D.scale
    local count = math.floor(96/band)
    for i = 0, count-1 do D.rect(0, band*i, w, band, '000000', 60+math.floor(195*i/count)) end
    if T.skin.bar then return end
    -- Corto, para no oscurecer los subtítulos que quedan justo encima
    local base = math.floor((h-87)*D.scale)/D.scale
    local short = math.floor(38/band)
    for i = 1, short do D.rect(0, base-band*i, w, band, '000000', 50+math.floor(205*i/short)) end
    D.rect(0, base, w, h-base, '000000', 50)
end
local function pill(text, y, icon)
    local a = B.length(text)*8.4+44+(icon and 26 or 0)
    -- Con un panel abierto se centra en lo que queda libre
    local mid = S.panel and math.max(a/2+12, (D.w-400)/2) or D.w/2
    -- Un aviso largo junto a un panel taparía el título
    if S.panel and y < 60 and mid-a/2 < 320 then y = y+46 end
    D.rounded(mid-a/2, y, a, 38, 9, T.over.panel, 12)
    if icon then D.glyph(mid-a/2+18, y+20, icon, 17, 'FFFFFF', 4) end
    D.label(mid+(icon and 13 or 0), y+18, text, 17, 'FFFFFF')
end
-- Vídeo pequeño: pausa, una salida siempre visible y el avance
local function floating(active)
    local w, h = D.w, D.h
    T.with(T.over, function()
        if active then D.rect(0, 0, w, h, '000000', 120) end
        W.button('float:back', w-52, 10, 42, 38, '', window.float, {icon=G.window, size=15, fill='1B1B21', name='Volver al tamaño anterior'})
        if active then
            W.button('float:close', 10, 10, 42, 38, '', S.quit, {icon=G.back, size=15, fill='1B1B21', name='Volver a la biblioteca'})
            W.button('float:pause', w/2-32, h/2-30, 64, 60, '', require('actions').pause, {icon=S.pause and G.play or G.pause, size=30, name=S.pause and 'Reproducir' or 'Pausar'})
            D.label(14, h-24, B.clock(S.position)..' / '..B.clock(S.duration), 16, 'FFFFFF', 4)
        end
        local ratio = S.duration > 0 and math.min(1, S.position/S.duration) or 0
        D.rect(0, h-4, w, 4, 'FFFFFF', 170)
        D.rect(0, h-4, w*ratio, 4, T.skin.accent)
    end)
end

local function measure()
    local ow, oh = mp.get_osd_size()
    if not ow or ow < 1 or oh < 1 then return false end
    local hidpi = mp.get_property_number('display-hidpi-scale', 1)
    D.scale = math.max(math.min(ow/980, oh/525), hidpi*(S.floating and 0.8 or 0.95))*cfg.size/100
    D.w, D.h = ow/D.scale, oh/D.scale
    local mouse = mp.get_property_native('mouse-pos', {})
    W.mouse_in = mouse.hover == true
    W.mx, W.my = (mouse.x or 0)/D.scale, (mouse.y or 0)/D.scale
    M.near = W.mouse_in and (S.floating or W.my > D.h-130 or W.my < 76)
    return true
end
function M.draw()
    if not S.ready or not measure() then return end
    S.dirty = false
    local card = S.card
    if card and card.till and now() >= card.till then card.till = nil; return episode.go_next() end
    if S.undo and now() > S.undo.till then S.undo = nil end
    D.data, W.hits = {}, {}
    local w, h = D.w, D.h
    local modal = card and card.kind ~= 'fluid'
    local active = S.panel or S.drag or S.focus or modal or (S.pause and not S.hidden) or now()-S.last < cfg.hide
    local visible = not (card and card.kind == 'next') and not S.floating and active
    M.visible = visible
    lift_subtitles(visible)
    if visible then
        shade()
        T.with(T.over, function()
            W.icon('bar:quit', 42, 40, G.back, S.quit, 'Volver a la biblioteca', 20)
            D.pair(72, 39, B.cut(session.title, 60)..'   ', 21, session.label..(cfg.private and '   ·   Sin historial' or ''), 17, 'FFFFFF', 'C4C4CE')
        end)
        bar.draw()
    else thumbs.hide() end
    if S.floating and not card then floating(active) end
    local skip = not card and not S.panel and not S.floating and (S.undo or marks.target())
    if skip then
        local y = visible and h-(T.skin.bar and 156 or 140) or h-64
        T.with(T.over, function()
            if S.undo then
                W.button('bar:undo', w-206, y, 176, 38, 'Deshacer el salto', marks.undo, {fill='1B1B21', size=16, icon=G.undo, width=150})
            else
                W.button('bar:intro', w-206, y, 176, 38, skip.kind.skip, marks.skip, {fill='1B1B21', size=16, icon=G.next, width=skip.kind.width})
            end
        end)
    end
    if S.panel then
        -- La barra sigue activa con un panel abierto, pero Tab recorre solo el panel
        for _, b in ipairs(W.hits) do b.under = true end
        panels.draw()
    end
    if card then
        if modal then W.hits = {} end
        cards[card.kind]()
    end
    if S.toast then
        if now() > S.toast.till then S.toast = nil else pill(S.toast.text, 28) end
    end
    if timeline.waiting() then
        local percent = S.starved and mp.get_property_number('cache-buffering-state', 0)
        pill('Esperando datos…'..(percent and '  '..percent..' %' or ''), h/2-19, G.clock)
    end
    if S.focus then
        local found = false
        for _, b in ipairs(W.hits) do if b.id == S.focus then found = true end end
        if not found and not S.drag then S.focus = nil end
    end
    area('candy-bar', visible and not modal, 0, h-105, w, 105)
    if modal or S.floating then area('candy-panel', modal or false, 0, 0, w, h)
    elseif S.panel or card then area('candy-panel', true, w-450, 0, 450, h)
    elseif skip then area('candy-panel', true, w-215, visible and h-160 or h-70, 215, 50)
    else area('candy-panel', false) end
    overlay.res_x, overlay.res_y = w, h
    local text = table.concat(D.data, '\n')
    if text ~= shown or shown_w ~= w or shown_h ~= h then
        shown, shown_w, shown_h = text, w, h
        overlay.data = text
        if text == '' then overlay:remove() else overlay:update() end
    end
end
-- Con los controles ocultos basta con mirar de vez en cuando si hay que mostrar algo
local tick = 0
mp.add_periodic_timer(1/24, function()
    tick = tick+1
    if S.dirty or M.visible or S.card or S.toast or S.undo or S.floating or timeline.pending() or tick%6 == 0 then M.draw() end
end)
return M
