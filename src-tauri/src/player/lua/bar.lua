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
local room = require 'room'
local chat = require 'chat'
local G, cfg = T.G, B.cfg
local t = B.t
local WIDTH = {next=42, smooth=158, speed=54, full=42, shot=42, list=42, float=42}
local M = {}

local function jump(id, x, y, dir)
    local C = T.C
    local hover, focused = W.hit(id, x-24, y-22, 48, 44, function() A.seek(dir*cfg.seek) end,
        t(dir > 0 and 'actions.forward' or 'actions.back', {n=cfg.seek}))
    local color = hover and C.accent or C.fg
    D.glyph(x, y, dir > 0 and G.retry or G.rewind, 33, color)
    D.label(x, y, cfg.seek, 13, color)
    if focused then W.ring(x-24, y-22, 48, 44, 8) end
end
local function pause_button(mid, y)
    local C = T.C
    local stopped = S.card and S.card.kind == 'stopped'
    local still = room.still() or stopped
    local hover, focused = W.hit('bar:pause', mid-26, y-22, 52, 44, stopped and episode.retry or A.pause, t(still and 'actions.play' or 'actions.pause'))
    local r = C.bar and 19 or 22
    local radius = C.shape == 'square' and 8 or r
    local fill = C.pause
    if hover then fill = C.bar and T.mix(fill, C.fg, 0.16) or C.accent end
    D.rounded(mid-r, y-r, r*2, r*2, radius, fill)
    D.glyph(mid+(still and 1 or 0), y, still and G.play or G.pause, r+3, C.pause_fg)
    if focused then W.ring(mid-r, y-r, r*2, r*2, radius) end
end
local function volume(x0, y, slider)
    local C = T.C
    W.icon('bar:mute', x0+10, y, (S.mute or S.volume == 0) and G.mute or G.volume, A.mute, t(S.mute and 'actions.unmute' or 'actions.mute'), 24)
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
local optional = {}
function optional.smooth(x, y, segmented)
    local C, on = T.C, image.on()
    local function style(active, extra)
        extra.size, extra.fill, extra.color = 16, active and C.accent or nil, active and C.on or C.fg
        return extra
    end
    if not segmented then
        W.button('bar:fluid', x-80, y-17, 76, 34, t(on and 'modes.smooth' or 'modes.original'), function() image.set(not on) end,
            {name=on and image.engine()..'. '..t('bar.toOriginal') or t('bar.toSmooth'), size=16, fill=on and C.accent or C.soft, color=on and C.on or C.fg})
        return 80
    end
    W.button('bar:original', x-158, y-17, 74, 34, t('modes.original'), function() if on then image.set(false) end end, style(not on, {}))
    W.button('bar:fluid', x-82, y-17, 78, 34, t('modes.smooth'), function() if not on then image.set(true) end end,
        style(on, {name=on and image.engine() or t('bar.toSmooth'), icon=on and G.moon or nil, width=70}))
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
        W.icon('bar:'..id, x-22, y, type(code) == 'function' and code() or code, fn, type(name) == 'function' and name() or name, size or 23)
        return 42
    end
end
optional.full = simple('full', function() return S.fullscreen and G.window or G.full end, window.fullscreen,
    function() return t(S.fullscreen and 'actions.exitFullScreen' or 'actions.fullScreen') end)
optional.shot = simple('shot', G.camera, A.capture, t('actions.shot'))
optional.next = simple('next', G.next, episode.next, t('actions.next'), 24)
optional.list = simple('list', G.list, function() require('panels').open('list') end, t('bar.list'))
optional.float = simple('float', G.float, window.float, t('actions.float'))

local hovering, since, hint
local shortcuts = {original='smooth', fluid='smooth'}
local no_hint = {['bar:time']=true, ['bar:intro']=true, ['bar:undo']=true}
function M.hint(enabled, skip)
    local target
    if enabled and not S.drag then
        for _, b in ipairs(W.hits) do
            if not no_hint[b.id] and b.name and b.name ~= '' then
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
    if not hint or hint.text ~= target.name or hint.key ~= key then
        local cap = key and key ~= '' and B.keyname(key)
        hint = {key=key, text=target.name, wide=D.text_width(target.name, 16), cap=cap,
            cap_width=cap and math.max(22, D.text_width(cap, 14)+10) or 0}
    end
    local C = T.C
    local width = hint.wide+24+(hint.cap and hint.cap_width+6 or 0)
    local x = math.max(12, math.min(D.w-width-12, target.x+(target.w-width)/2))
    local y = target.y < 80 and 66 or D.h-(C.bar and 144 or 132)
    if skip and target.y >= 80 and x+width > D.w-218 then y = D.h-198 end
    D.rounded(x, y+2, width, 34, 9, '000000', 210)
    D.rounded(x, y, width, 34, 9, C.panel)
    D.label(x+12+hint.wide/2, y+17, hint.text, 16, C.fg)
    if hint.cap then
        local left = x+width-7-hint.cap_width
        D.rounded(left, y+6, hint.cap_width, 22, 5, C.soft)
        D.label(left+hint.cap_width/2, y+17, hint.cap, 14, C.dim)
    end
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

    local mid = w/2
    local upcoming, with_next, with_full, rest = episode.upcoming(), false, false, {}
    for i, key in ipairs(cfg.controls) do
        if key == 'full' then with_full = true end
        if key == 'next' and i == 1 then with_next = upcoming ~= nil
        elseif optional[key] and (key ~= 'next' or upcoming) then rest[#rest+1] = key end
    end
    local right = x1+10
    local free = right-mid-100-(room.on and 44 or 0)
    local tracks_width = 172
    local function needed(segmented, label)
        local sum = 52+(label and tracks_width or 44)
        for _, key in ipairs(rest) do sum = sum+(key == 'smooth' and not segmented and 80 or WIDTH[key]) end
        return sum
    end
    -- Budget for compact controls before dropping optional buttons.
    if with_next and free-65 < 52+44+(with_full and 42 or 0) then with_next = false end
    if with_next then free = free-65 end
    for i = #rest, 1, -1 do
        if needed(false, false) <= free then break end
        if rest[i] ~= 'full' then table.remove(rest, i) end
    end
    local label = needed(false, true) <= free
    local segmented = needed(true, label) <= free

    local tx = volume(x0, y, mid-100-x0 > 305)
    if mid-tx > 235 then
        D.pair(tx, y, B.clock(pos)..'  ', 18, '/  '..(S.duration > 0 and B.clock(S.duration) or '--:--'), 18, C.fg, C.dim)
    else
        D.label(tx, y, B.clock(pos), 17, C.fg, 4)
    end
    jump('bar:back', mid-64, y, -1)
    pause_button(mid, y)
    jump('bar:forward', mid+64, y, 1)
    if with_next then W.icon('bar:next', mid+126, y, G.next, episode.next, t('actions.next'), 24) end

    local x = right
    local function toggle(id, a, text, panel, on, style)
        style.fill = on and T.mix(C.bar or C.panel, C.accent, 0.16) or nil
        style.color = on and C.accent or C.fg
        W.button(id, x-a, y-(style.high or 18), a-2, (style.high or 18)*2, text, function() require('panels').open(panel) end, style)
    end
    toggle('bar:more', 46, '', 'more', S.panel == 'more', {icon=G.more, size=20, high=19, name=t('titles.more')})
    x = x-52
    if room.on then
        local open, unread = chat.frame() ~= nil, room.unread
        W.button('bar:chat', x-44, y-19, 42, 38, '', chat.toggle, {icon=G.message, size=19, color=open and C.accent or C.fg,
            fill=open and T.mix(C.bar or C.panel, C.accent, 0.16) or nil, name=unread > 0 and t('room.unread', {n=unread}) or t('titles.chat')})
        if unread > 0 then
            local text = unread > 9 and '9+' or tostring(unread)
            local wide = #text > 1 and 24 or 17
            D.rounded(x-13-wide/2, y-20, wide, 17, 8.5, C.accent, 0, C.bar or '0B0B11', 2)
            D.label(x-13, y-12.5, text, 12, C.on)
        end
        x = x-44
    end
    for i = #rest, 1, -1 do x = x-optional[rest[i]](x, y, segmented) end
    toggle('bar:tracks', label and tracks_width or 44, label and t('bar.tracks') or '', 'tracks',
        S.panel == 'tracks' or S.panel == 'doubt', {icon=G.cc, size=label and 17 or 21, width=144, name=t('bar.tracks')})

    -- The timeline comes first in tab order, followed by the buttons from left to right.
    table.sort(W.hits, function(a, b)
        if (a.id == 'bar:time') ~= (b.id == 'bar:time') then return a.id == 'bar:time' end
        return a.x < b.x
    end)
end
return M
