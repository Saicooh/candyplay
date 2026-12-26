-- Barra de controles inferior. En ventanas estrechas resume primero los de la derecha.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local A = require 'actions'
local image = require 'image'
local episode = require 'episode'
local timeline = require 'timeline'
local thumbs = require 'thumbs'
local window = require 'window'
local G, cfg = T.G, B.cfg
local t = B.t
local WIDTH = {next=42, smooth=158, speed=54, full=42, shot=42, list=42, float=42}
local M = {}

local function jump(id, x, y, dir)
    local C = T.C
    local hover, focused = W.hit(id, x-24, y-22, 48, 44, function() A.seek(dir*cfg.seek) end,
        t(dir > 0 and 'actions.forward' or 'actions.back', {n=cfg.seek}))
    local color = hover and C.accent or C.fg
    local path = 'm 16 0 l 16 10 9 5 16 0 m 15 4 b 33 4 33 31 15 31 b 0 31 -3 13 7 7 l 8 9 b 0 14 2 29 15 29 b 30 29 30 6 15 6 l 15 4'
    if dir > 0 then path = path:gsub('([%-0-9]+) ([0-9]+)', function(a, b) return (30-tonumber(a))..' '..b end) end
    D.shape(x-15, y-18, path, color)
    D.label(x, y, cfg.seek, 13, color)
    if focused then W.ring(x-24, y-22, 48, 44, 7) end
end
local function pause_button(mid, y)
    local C = T.C
    local stopped = S.card and S.card.kind == 'stopped'
    local still = S.pause or stopped
    local hover, focused = W.hit('bar:pause', mid-26, y-22, 52, 44, stopped and episode.retry or A.pause, t(still and 'actions.play' or 'actions.pause'))
    local color = hover and C.fg or C.pause
    if hover and not C.shape then D.rounded(mid-21, y-21, 42, 42, 21, C.accent, 195) end
    if C.shape then
        D.rounded(mid-19, y-19, 38, 38, C.shape == 'circle' and 19 or 8, C.pause, hover and 40 or 0)
        color = C.pause_fg
    end
    if still then D.glyph(mid+1, y+1, G.play, C.shape and 19 or 26, color)
    else
        local a, b = C.shape and 4 or 6, C.shape and 16 or 26
        D.rounded(mid-a-3, y-b/2, a, b, 1.5, color)
        D.rounded(mid+3, y-b/2, a, b, 1.5, color)
    end
    if focused then W.ring(mid-24, y-22, 48, 44, 8) end
end
local function volume(x0, y, slider)
    local C = T.C
    W.icon('bar:mute', x0+10, y, (S.mute or S.volume == 0) and G.mute or G.volume, A.mute, t(S.mute and 'actions.unmute' or 'actions.mute'), 21)
    local x = x0+42
    if not slider then return x end
    local v = S.drag and S.drag.id == 'bar:volume' and S.drag.value or S.volume/100
    local _, focused = W.hit('bar:volume', x-6, y-12, 92, 24, function() end, t('bar.volume', {n=math.floor(v*100+0.5)}),
        {x=x, w=80, set=function(n) A.set_volume(math.floor(n*100+0.5)) end})
    D.rounded(x, y-1.5, 80, 3, 1.5, C.rail, 90)
    D.rounded(x, y-1.5, math.max(3, 80*v), 3, 1.5, C.fg)
    D.rounded(x+80*v-4.5, y-4.5, 9, 9, 4.5, C.fg)
    if focused then W.ring(x-6, y-10, 92, 20, 6) end
    return x+108
end
-- Cada control opcional se dibuja a la izquierda del anterior
local optional = {}
function optional.smooth(x, y, segmented)
    local C, on = T.C, image.on()
    local function style(active, extra)
        extra.size, extra.fill, extra.color = 16, active and C.accent or nil, active and C.on or C.fg
        return extra
    end
    if not segmented then
        W.button('bar:fluid', x-84, y-17, 80, 34, t(on and 'modes.smooth' or 'modes.original'), function() image.set(not on) end,
            style(on, {name=t(on and 'bar.toOriginal' or 'bar.toSmooth')}))
        return 84
    end
    W.button('bar:original', x-158, y-17, 74, 34, t('modes.original'), function() if on then image.set(false) end end, style(not on, {}))
    W.button('bar:fluid', x-82, y-17, 78, 34, t('modes.smooth'), function() if not on then image.set(true) end end, style(on, {icon=on and G.moon or nil, width=70}))
    return 158
end
function optional.speed(x, y)
    local text = B.rate(S.speed)
    W.button('bar:speed', x-54, y-18, 50, 36, text, function() require('panels').open('speed') end,
        {name=t('bar.speed', {rate=text}), color=S.speed ~= 1 and T.C.accent or T.C.fg})
    return 54
end
local function simple(id, code, fn, name, size)
    return function(x, y)
        W.icon('bar:'..id, x-22, y, type(code) == 'function' and code() or code, fn, type(name) == 'function' and name() or name, size or 20)
        return 42
    end
end
optional.full = simple('full', function() return S.fullscreen and G.window or G.full end, window.fullscreen,
    function() return t(S.fullscreen and 'actions.exitFullScreen' or 'actions.fullScreen') end)
optional.shot = simple('shot', G.camera, A.capture, t('actions.shot'))
optional.next = simple('next', G.next, episode.next, t('actions.next'), 21)
optional.list = simple('list', G.list, function() require('panels').open('list') end, t('bar.list'))
optional.float = simple('float', G.float, window.float, t('actions.float'))

-- La ayuda aparece al detener el puntero o al recorrer la barra con Tab.
local hovering, since
local shortcuts = {tracks='tracks', original='smooth', fluid='smooth', intro='intro', undo='intro'}
function M.hint(enabled, skip)
    local target
    if enabled and not S.drag then
        for _, b in ipairs(W.hits) do
            if b.id ~= 'bar:time' and b.name and b.name ~= '' then
                if S.focus == b.id then target = b; break end
                if W.mouse_in and W.mx >= b.x and W.mx <= b.x+b.w and W.my >= b.y and W.my <= b.y+b.h then
                    target = b
                end
            end
        end
    end
    if not target then hovering = nil; return end
    if hovering ~= target.id then hovering, since = target.id, B.now() end
    if S.focus ~= target.id and B.now()-since < 0.4 then return end
    local id = target.id:match('^bar:(.+)')
    local key = cfg.keys[shortcuts[id] or id]
    local text = target.name
    if key and key ~= '' then text = text..'   ·   '..B.keyname(key) end
    local width = B.length(text)*8+26
    local x = math.max(12, math.min(D.w-width-12, target.x+(target.w-width)/2))
    local y = target.y < 80 and 70 or D.h-(T.skin.bar and 142 or 128)
    if skip and target.y >= 80 and x+width > D.w-218 then y = D.h-196 end
    D.rounded(x, y, width, 30, 7, '19191F', 8, '424249')
    D.label(x+width/2, y+15, text, 15, 'FFFFFF')
end

function M.draw()
    local C, w, h = T.C, D.w, D.h
    local y, line, x0, x1 = h-41, h-83, 40, w-40
    if C.bar then
        y, line, x0, x1 = h-48, h-82, 56, w-56
        D.rounded(24, h-100, w-48, 82, C.radius, C.bar, 6, C.border or C.bar, C.border and 3 or 1)
        if C.dots then
            for i = 0, 2 do
                for j = 0, 6 do
                    D.rect(32+i*6, h-88+j*9, 2.5, 2.5, C.accent, 90)
                    D.rect(w-46+i*6, h-88+j*9, 2.5, 2.5, C.accent, 90)
                end
            end
        end
    end
    local pos, pointing = timeline.draw(x0, x1, line)
    if not pointing then thumbs.hide() end

    -- Los controles de la derecha se resumen antes que la pausa o las pistas
    local mid = w/2
    local upcoming, with_next, with_full, rest = episode.upcoming(), false, false, {}
    for i, key in ipairs(cfg.controls) do
        if key == 'full' then with_full = true end
        if key == 'next' and i == 1 then with_next = upcoming ~= nil
        elseif optional[key] and (key ~= 'next' or upcoming) then rest[#rest+1] = key end
    end
    local function needed(segmented)
        local sum = 52+98+(#rest > 0 and 14 or 0) -- Más, Pistas y el separador
        for _, key in ipairs(rest) do sum = sum+(key == 'smooth' and not segmented and 84 or WIDTH[key]) end
        return sum
    end
    local right = x1+10
    local free = right-mid-100
    local next_width = with_next and 65 or 0
    free = free-next_width
    local segmented = needed(true) <= free
    local compact = not segmented and needed(false) > free
    if compact then
        -- Incluso a 620 px caben los tres iconos. El siguiente episodio también está en Más.
        if free < 52+44+(with_full and 42 or 0) then
            with_next, free = false, free+next_width
        end
        -- Sin separador y con Pistas como icono se ganan 68. Si aún falta sitio, se quitan botones desde el final.
        for i = #rest, 1, -1 do
            if needed(false)-68 <= free then break end
            if rest[i] ~= 'full' then table.remove(rest, i) end
        end
    end

    local tx = volume(x0, y, mid-100-x0 > 305)
    if mid-tx > 235 then
        D.pair(tx, y, B.clock(pos)..'  ', 18, '/  '..(S.duration > 0 and B.clock(S.duration) or '--:--'), 18, C.fg, C.dim)
    else
        D.label(tx, y, B.clock(pos), 17, C.fg, 4)
    end
    jump('bar:back', mid-66, y, -1)
    pause_button(mid, y)
    jump('bar:forward', mid+66, y, 1)
    if with_next then W.icon('bar:next', mid+133, y, G.next, episode.next, t('actions.next'), 21) end

    local x = right
    local function toggle(id, a, text, panel, on, style)
        style.fill = on and T.mix(style.base or C.panel, C.accent, 0.3) or nil
        style.color = on and C.accent or C.fg
        W.button(id, x-a, y-(style.high or 18), a-2, (style.high or 18)*2, text, function() require('panels').open(panel) end, style)
    end
    toggle('bar:more', 46, '', 'more', S.panel == 'more', {icon=G.more, size=17, high=19, name=t('titles.more')})
    x = x-52
    for i = #rest, 1, -1 do x = x-optional[rest[i]](x, y, segmented) end
    if #rest > 0 and not compact then D.rect(x-7, y-11, 1, 22, C.dim, 130); x = x-14 end
    local narrow = x-98 < mid+(with_next and 165 or 100)
    toggle('bar:tracks', narrow and 44 or 98, narrow and '' or t('titles.tracks'), 'tracks', S.panel == 'tracks' or S.panel == 'doubt',
        {icon=G.cc, width=76, base=C.bar or C.panel, name=t('bar.tracks')})

    -- Orden de tabulación de izquierda a derecha
    table.sort(W.hits, function(a, b)
        if (a.id == 'bar:time') ~= (b.id == 'bar:time') then return a.id == 'bar:time' end
        return a.x < b.x
    end)
end
return M
