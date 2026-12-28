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
local fps = require 'fps'
local image = require 'image'
local G, cfg, session, now = T.G, B.cfg, B.session, B.now
local t = B.t
local M = {}
local overlay = mp.create_osd_overlay('ass-events')
local shown, shown_w, shown_h = '', nil, nil

-- Dentro de los controles, arrastrar no mueve la ventana
local BAR_HEIGHT = 108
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
    local lift = visible and (T.skin.bar and 122 or 118) or 0
    local target = math.floor(100-lift/D.h*100)
    if target ~= subtitle_pos then
        mp.set_property_number('sub-pos', target)
        subtitle_pos = target
    end
end
local gradient
local function shade()
    -- Franjas de píxeles enteros, para que no se noten las uniones
    local w, h = D.w, D.h
    if D.opacity == 1 and gradient and gradient.w == w and gradient.h == h and gradient.scale == D.scale then
        D.data[#D.data+1] = gradient.text
        return
    end
    local start = #D.data+1
    local band = math.max(1, math.floor(3*D.scale+0.5))/D.scale
    local count = math.floor(125/band)
    for i = 0, count-1 do D.rect(0, band*i, w, band, '000000', 32+math.floor(223*(i/count)^1.45)) end
    if not T.skin.bar then
        -- Degradado continuo bajo el diálogo y los controles de Medianoche.
        local count_bottom = math.floor(math.min(224, h*0.36)/band)
        for i = 1, count_bottom do
            local t = i/count_bottom
            D.rect(0, h-band*i, w, band, '05040B', 12+math.floor(243*t*t*(3-2*t)))
        end
    end
    if D.opacity == 1 then
        gradient = {w=w, h=h, scale=D.scale, text=table.concat(D.data, '\n', start)}
    end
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
        W.button('float:back', w-52, 10, 42, 38, '', window.float, {icon=G.window, size=15, fill='1B1B21', name=t('window.unfloat')})
        if active then
            W.button('float:close', 10, 10, 42, 38, '', S.quit, {icon=G.back, size=15, fill='1B1B21', name=t('actions.quit')})
            W.button('float:pause', w/2-32, h/2-30, 64, 60, '', require('actions').pause, {icon=S.pause and G.play or G.pause, size=30, name=t(S.pause and 'actions.play' or 'actions.pause')})
            D.label(14, h-24, B.clock(S.position)..' / '..B.clock(S.duration), 16, 'FFFFFF', 4)
        end
        local ratio = S.duration > 0 and math.min(1, S.position/S.duration) or 0
        D.rect(0, h-4, w, 4, 'FFFFFF', 170)
        D.rect(0, h-4, w*ratio, 4, T.skin.accent)
    end)
end

function M.pointer()
    local mouse = mp.get_property_native('mouse-pos', {})
    W.mouse_in = mouse.hover == true
    W.mx, W.my = (mouse.x or 0)/D.scale, (mouse.y or 0)/D.scale
    M.near = W.mouse_in and (S.floating or W.my > D.h-130 or W.my < 76)
end
local function measure()
    local ow, oh = mp.get_osd_size()
    if not ow or ow < 1 or oh < 1 then return false end
    local hidpi = mp.get_property_number('display-hidpi-scale', 1)
    D.scale = math.max(math.min(ow/1280, oh/720), hidpi*(S.floating and 0.8 or 0.95))*cfg.size/100
    if not S.floating then D.scale = math.min(D.scale, ow/620, oh/360) end
    D.w, D.h = ow/D.scale, oh/D.scale
    M.pointer()
    return true
end
local last_draw, frame, animating = -math.huge, 1/60, false
local cursor_visible
mp.observe_property('display-fps', 'number', function(_, hz)
    frame = 1/math.min(240, hz and hz > 0 and hz or 60)
    S.dirty = true
end)
mp.observe_property('osd-dimensions', 'native', function() S.dirty = true end)
function M.draw()
    last_draw = now()
    if not S.ready then return end
    animating = false
    if not measure() then S.dirty = false; return end
    if M.moved then
        M.moved = false
        if S.drag then S.drag.update(false)
        elseif W.mouse_in then S.wake() end
    end
    S.dirty = false
    local card = S.card
    if card and card.till and now() >= card.till then card.till = nil; return episode.go_next() end
    if S.undo and now() > S.undo.till then S.undo = nil end
    -- El último dibujo mantiene la barra hasta que el puntero sale de ella.
    -- H y Esc pueden ocultarla expresamente aunque el puntero siga encima.
    if W.hovered and S.last ~= -math.huge then S.last = now() end
    D.data, W.hits, W.panel, W.hovered = {}, {}, nil, false
    local w, h = D.w, D.h
    local modal = card and card.kind ~= 'fluid'
    local pinned = S.panel ~= nil or S.drag ~= nil or S.focus ~= nil or modal
    local remaining = cfg.hide-(now()-S.last)
    local active = pinned or (S.pause and not S.hidden) or remaining > 0
    local visible = not (card and card.kind == 'next') and not S.floating and active
    M.visible = visible
    -- El cursor sigue a los controles, también en la ventana flotante y las tarjetas.
    local interactive = active or card ~= nil
    if cursor_visible ~= interactive then
        mp.set_property('cursor-autohide', interactive and 'no' or 'always')
        cursor_visible = interactive
    end
    image.controls(interactive)
    lift_subtitles(visible)
    local bar_opacity = 1
    if visible then
        if not cfg.reducedMotion and not (pinned or S.pause) then
            animating = remaining <= 0.18 + 1/30
            bar_opacity = math.min(1, remaining/0.18)
            D.opacity = bar_opacity
        end
        shade()
        T.with(T.over, function()
            W.icon('bar:quit', 42, 40, G.back, S.quit, t('actions.quit'), 20)
            local reserve = S.panel and 630 or (S.fullscreen and 255 or 360)
            if cfg.private then reserve = reserve+120 end
            D.pair(72, 39, B.fit(session.title, math.max(8, math.floor((w-reserve)/11)))..'   ', 21, session.label..(cfg.private and '   ·   '..t('window.noHistory') or ''), 17, 'FFFFFF', 'C4C4CE')
            if not S.fullscreen and not S.panel and not card then
                W.icon('window:minimize', w-132, 40, G.minimize, window.minimize, t('window.minimize'), 14)
                W.icon('window:maximize', w-86, 40, G.maximize, window.maximize, t('window.maximize'), 14)
                W.icon('window:close', w-40, 40, G.close, S.quit, t('window.close'), 15)
            end
        end)
        bar.draw()
        D.opacity = 1
    else thumbs.hide() end
    if S.floating and not card then floating(active) end
    if S.fps and not modal then
        -- Bajo el título, o bajo los botones de la ventana flotante, mientras se ven
        fps.draw(12, visible and 72 or S.floating and active and 56 or 12)
    end
    local skip = not card and not S.panel and not S.floating and (S.undo or marks.target())
    if skip then
        local y = visible and h-(T.skin.bar and 156 or 140) or h-64
        T.with(T.over, function()
            if S.undo then
                W.button('bar:undo', w-206, y, 176, 38, t('marks.undo'), marks.undo, {fill='1B1B21', size=16, icon=G.undo, width=150})
            else
                W.button('bar:intro', w-206, y, 176, 38, skip.kind.skip, marks.skip, {fill='1B1B21', size=16, icon=G.next, width=skip.kind.width})
            end
        end)
    end
    D.opacity = bar_opacity
    bar.hint(visible and not card and not S.panel, skip)
    D.opacity = 1
    if S.panel then
        -- La barra sigue activa con un panel abierto, pero Tab recorre solo el panel
        for _, b in ipairs(W.hits) do b.under = true end
        if not cfg.reducedMotion and S.opened_at then
            local elapsed = now()-S.opened_at
            animating = elapsed < 0.16
            D.opacity = math.min(1, elapsed/0.14)
        end
        panels.draw()
        D.opacity = 1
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
        pill(t(percent and 'time.waitingAt' or 'time.waiting', {n=percent}), h/2-19, G.clock)
    end
    if S.focus then
        local found = false
        for _, b in ipairs(W.hits) do if b.id == S.focus then found = true end end
        if not found and not S.drag then S.focus = nil end
    end
    area('candy-head', visible and not S.fullscreen and not modal, 0, 0, w, 76)
    -- Incluye el reloj y los huecos entre los botones de la barra.
    W.hovered = active and (W.hovered or (visible and W.mouse_in and W.my >= h-BAR_HEIGHT))
    area('candy-bar', visible and not modal, 0, h-BAR_HEIGHT, w, BAR_HEIGHT)
    if modal or S.floating then area('candy-panel', true, 0, 0, w, h)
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
-- Agrupa los movimientos recibidos entre dos refrescos. Una entrada nueva
-- adelanta el próximo dibujo aunque la barra esté oculta o el vídeo en pausa.
local timer, deadline
local function refresh()
    timer = nil
    M.draw()
end
mp.register_idle(function()
    if not S.ready then return end
    local at = now()
    local delay = 0.25
    if S.dirty or animating then
        delay = frame
    elseif (M.visible and not S.pause) or S.floating or S.card or S.toast or S.undo or timeline.pending() then
        delay = 1/30
    end
    local due = last_draw+delay
    if timer and deadline <= due then return end
    if timer then timer:kill() end
    deadline = due
    timer = mp.add_timeout(math.max(0, due-at), refresh)
end)
return M
