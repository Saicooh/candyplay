local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local episode = require 'episode'
local room = require 'room'
local chat = require 'chat'
local G = T.G
local t = B.t
local cards = {}

-- A jump may have landed on the end frame. These cards cover the usual undo button.
local function undo(x, y, a, b)
    local v = room.view
    if not v or not v.can or not v.undo or v.lost then return end
    local by = y > 74 and y-46 or y+b+12
    W.button('card:undo', x+a-180, by, 180, 36, t('room.undo'), function() room.undo(v.undo, v.media) end,
        {size=16, fill=T.C.panel, icon=G.undo, width=152})
end
function cards.next()
    local C, card = T.C, S.card
    local up = episode.upcoming()
    if not up then S.card = nil; return end
    local gap, opening = card.gap, room.opening()
    local a, b = 332, gap and 172 or 190
    local x, y = chat.edge(28)-a, D.w < 1120 and 26 or D.h-b-34
    local left = card.till and math.max(0, card.till-B.now())
    W.box(x, y, a, b)
    undo(x, y, a, b)
    local title = gap and up.gap or left and left > 8 and t('room.waitingAll')
        or left and t(up.queued and 'next.queuedIn' or 'next.titleIn', {n=math.ceil(left)})
        or t(up.queued and 'next.queued' or 'next.title')
    D.label(x+22, y+31, B.cut(title, 38), 18, C.fg, 4)
    D.label(x+22, y+70, B.fit(up.title ~= '' and up.title or up.label, 30), 21, C.fg, 4)
    if up.title ~= '' then D.label(x+22, y+96, gap and t('next.available', {label=up.label}) or up.label, 16, C.dim, 4, T.TEXT) end
    if left and left <= 8 then
        D.rounded(x+22, y+118, a-44, 3, 1.5, C.rail, 120)
        D.rounded(x+22, y+118, math.max(3, (a-44)*left/8), 3, 1.5, C.accent)
    elseif room.on and not gap then
        D.label(x+22, y+121, room.returning and B.fit(room.waiting(), 34)
            or opening and t('room.opening') or room.denied() and t('room.hostPicks', {name=room.host and room.host.name or '?'})
            or t('room.forAll'), 15, C.dim, 4, T.TEXT)
    end
    local by = y+b-52
    W.button('card:cancel', x+22, by, card.done and 126 or 100, 36, t(card.done and not left and 'actions.series' or 'next.cancel'), function()
        if room.on and left then card.till, card.held = nil, true; return end
        if card.done then return S.quit() end
        if card.resume then mp.set_property_bool('pause', false) end
        S.card = nil
    end, {size=16, fill=C.soft})
    if opening or room.denied() then return end
    local px = x+22+(card.done and 134 or 108)
    local shown = room.view
    W.button('card:next', px, by, x+a-22-px, 36, t(left and 'next.now' or 'next.play'), function()
        if S.card ~= card or (shown and not room.current(shown)) then return end
        episode.go_next()
    end, {size=16, fill=C.solid, color=C.solid_fg, icon=G.play, width=left and 144 or 100})
end
-- The others can still choose something, so the player stays open.
function cards.last()
    local C = T.C
    local a, b = 332, 148
    local x, y = chat.edge(28)-a, D.w < 1120 and 26 or D.h-b-34
    W.box(x, y, a, b)
    undo(x, y, a, b)
    D.label(x+22, y+31, t('room.lastTitle'), 18, C.fg, 4)
    D.label(x+22, y+62, t('room.lastText'), 16, C.dim, 4, T.TEXT)
    W.button('card:back', x+22, y+b-52, 196, 36, t('actions.quit'), S.quit, {size=16, fill=C.soft, icon=G.back, width=172})
end
function cards.stopped()
    local C, card = T.C, S.card
    D.rect(0, 0, D.w, D.h, '05040A', 90)
    local a, b = 470, 214
    local x, y = (D.w-a)/2, (D.h-b)/2
    W.box(x, y, a, b)
    D.glyph(x+26, y+46, G.unplug, 28, C.accent, 4)
    D.label(x+72, y+44, t('stopped.at', {time=B.clock(card.at)}), 23, C.fg, 4)
    D.label(x+28, y+90, B.cut(card.reason, 58), 17, C.dim, 4, T.TEXT)
    D.label(x+28, y+115, t('stopped.kept'), 17, C.dim, 4, T.TEXT)
    W.button('card:back', x+72, y+154, 164, 38, t('actions.series'), S.quit, {size=16, fill=C.soft, icon=G.back, width=142})
    W.button('card:retry', x+246, y+154, 200, 38, t('stopped.retry', {time=B.clock(card.at)}), episode.retry,
        {size=16, fill=C.solid, color=C.solid_fg, icon=G.retry, width=180})
end
function cards.fluid()
    local C, card = T.C, S.card
    local a, b = 330, card.open and 156 or 130
    local x, y = chat.edge(28)-a, 26
    W.box(x, y, a, b)
    D.glyph(x+22, y+31, G.info, 19, C.accent, 4)
    D.label(x+52, y+30, t('smooth.unavailable'), 18, C.fg, 4)
    D.label(x+22, y+62, t('smooth.stillOriginal'), 16, C.dim, 4, T.TEXT)
    if card.open then D.label(x+22, y+86, B.cut(card.reason, 50), 15, C.dim, 4, T.TEXT) end
    W.button('card:why', x+12, y+b-48, 118, 34, t(card.open and 'smooth.hide' or 'smooth.why'), function() card.open = not card.open end,
        {size=16, icon=card.open and G.down or G.right})
    W.button('card:ok', x+a-124, y+b-48, 102, 34, t('smooth.ok'), function() S.card = nil end, {size=16, fill=C.soft})
end
function cards.power()
    local card, C = S.card, T.C
    local x,y = (D.w-344)/2,(D.h-160)/2
    D.rect(0,0,D.w,D.h,'090812',112)
    W.box(x,y,344,160)
    D.glyph(x+32,y+33,G.clock,21,C.accent,4)
    D.label(x+64,y+33,t(('tools.'..card.action)),20,C.fg,4)
    D.label(x+24,y+72,t('tools.countdown',{n=math.max(0,math.ceil(card.until_time-B.now()))}),16,C.dim,4,T.TEXT)
    W.button('card:cancel',x+24,y+100,296,38,t('tools.cancel'),require('comfort').cancel,{fill=C.solid,color=C.solid_fg})
end
return cards
