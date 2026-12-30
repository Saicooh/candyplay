-- What a room adds on top of the video. Names and messages come from other people.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local room = require 'room'
local chat = require 'chat'
local floats = require 'floats'
local people = require 'people'
local speech = require 'speech'
local G, cfg, now, t = T.G, B.cfg, B.now, B.t
local M = {zones={}} -- Where a double click must not change to full screen
local READ = 7 -- Seconds that a message stays

-- Who is in the room, in the top row. Returns the width it takes from the title.
function M.people(right)
    local list = room.people
    if #list == 0 then return 0 end
    local shown = math.min(#list, D.w < 760 and 3 or 4)
    local rest = #list-shown
    local width = 26+(shown-1)*20+(rest > 0 and 28 or 0)
    local x, y, slow = right-width, 40, room.waiting() ~= nil
    local hover, focused = W.hit('bar:room', x-9, y-20, width+18, 40, function() require('panels').open('room') end,
        t('room.people', {n=#list}))
    if hover then D.rounded(x-9, y-20, width+18, 40, 9, 'FFFFFF', 218) end
    if focused then W.ring(x-9, y-20, width+18, 40, 9) end
    local late = false
    for i, p in ipairs(list) do
        if i > shown then late = late or p.late
        else
            local cx = x+13+(i-1)*20
            D.rounded(cx-15, y-15, 30, 30, 15, slow and p.late and 'FFFFFF' or '17121A')
            people.face(cx, y, 26, p, people.off(p) or room.lost())
        end
    end
    if rest > 0 then D.label(right, y-1, '+'..rest, 15, slow and late and T.C.accent or T.C.dim, 6) end
    if room.mine() and #room.view.knocks > 0 then D.rounded(right-1, y-17, 10, 10, 5, T.C.accent, 0, '17121A', 2) end
    return width+24
end

-- What the others say while the chat is closed.
local function messages(visible, active, left)
    if chat.frame() or S.panel == 'room' or left < 200 then return false end
    local bar = T.skin.bar and 10 or 0
    -- Lifted subtitles reach higher than hidden controls.
    local lifted = visible and D.h >= 520 and tonumber(mp.get_property('sid'))
    local y = D.h-(chat.line() and (S.floating and 64 or 76) or S.floating and (active and 42 or 16) or lifted and 246+bar or 112+bar)
    local top, wide, at = S.floating and 58 or 76, math.min(300, left-120, D.w*0.5), now()
    local moving, count = false, 0
    for i = #room.messages, 1, -1 do
        local m = room.messages[i]
        if m.text and not m.mine then
            local age, rest = at-m.at, m.at+READ-at
            if rest <= 0 or count == (S.floating and 1 or 3) then break end
            if m.short ~= wide then
                m.short, m.brief, m.longest = wide, people.wrap(m.text, 17, wide, 3), D.advance(m.name, 14)
                for _, line in ipairs(m.brief) do m.longest = math.max(m.longest, D.advance(line, 17, T.TEXT)) end
            end
            local high = #m.brief*22+33
            if y-high < top then break end
            local share = cfg.reducedMotion and 1 or math.min(1, rest/0.35)
            local enter = cfg.reducedMotion and 0 or math.max(0, 1-age/0.3)^3
            D.opacity, moving = share*(1-enter), moving or share < 1 or enter > 0
            -- It comes in from the side with a little jump.
            local x = 24-46*enter+7*math.sin(math.min(1, age/0.45)*math.pi)*(cfg.reducedMotion and 0 or 1)
            moving = moving or not cfg.reducedMotion and age < 0.45
            D.rounded(x, y-high, m.longest+72, high, 14, T.C.panel, 28)
            people.face(x+26, y-high+26, 32, m)
            D.label(x+52, y-high+16, m.name, 14, people.tone(m.color, T.C.panel), 4)
            for j, line in ipairs(m.brief) do D.label(x+52, y-high+15+j*22, line, 17, T.C.fg, 4, T.TEXT) end
            y, count = y-high-8, count+1
        end
    end
    D.opacity = 1
    return moving
end
-- Goes under the panels. Returns whether something is moving.
function M.behind(visible, active, skip)
    local moving = false
    local card = S.card and S.card.kind ~= 'stopped'
    local right = S.panel and (W.beside or D.w-420)-14 or card and chat.edge(28)-346 or chat.edge(30)
    T.with(T.over, function() moving = messages(visible, active, right) end)
    local base = S.floating and D.h-64 or chat.frame() and D.h-(visible and 150 or 110) or D.h-(visible and 160 or 100)-(skip and 46 or 0)
    floats.place(right, base, S.floating and 60 or 96)
    return moving
end

local function door(visible)
    local knocks = room.mine() and room.view.knocks or {}
    local k = knocks[1]
    if not k or S.panel == 'room' then return end
    local C = T.C
    local a, b = math.max(196, math.min(300, (S.panel and W.panel and W.panel.x or D.w)-40)), 122
    local x, y = 20, (visible and 76 or S.floating and 58 or 24)+(S.fps and 36 or 0)+(S.toast and D.w < 900 and 46 or 0)
    M.zones.door = {x, y, a, b}
    W.sheet(x, y, a, b)
    people.face(x+32, y+36, 32, k)
    local units = math.floor((a-76)/7.6)
    local more = #knocks > 1
    D.label(x+58, y+(more and 26 or 35), B.fit(t('room.knock', {name=k.name}), units), 17, C.fg, 4)
    if more then D.label(x+58, y+47, B.fit(t('room.more', {n=#knocks-1}), units+3), 14, C.dim, 4, T.TEXT) end
    local half = (a-40)/2
    W.button('room:deny', x+16, y+72, half, 36, t('room.deny'), function() room.answer(k.id, false) end,
        {size=16, fill=C.soft, name=t('room.denyName', {name=k.name})})
    W.button('room:admit', x+24+half, y+72, half, 36, t('room.admit'), function() room.answer(k.id, true) end,
        {size=16, fill=C.solid, color=C.solid_fg, name=t('room.admitName', {name=k.name})})
end
-- The screen reader hears once why the video isn't moving.
local spoken = {}
local function announce(kind, text)
    if text and not spoken[kind] then speech.tell(text) end
    spoken[kind] = text ~= nil
end
-- Goes over everything. Returns whether it already explains why the video isn't moving.
function M.front(visible, loading, free)
    local told = false
    M.zones.door, M.zones.force = false, false
    T.with(T.over, function()
        local left, text, alone = room.count(), room.waiting()
        if S.card then return
        elseif left then
            D.rounded(D.w/2-46, D.h/2-46, 92, 92, 46, '0B0B11', 70)
            D.label(D.w/2, D.h/2-3, tostring(math.ceil(left)), 54, 'FFFFFF')
            told = true
            return
        end
        if alone and loading then text = nil end
        if not text and room.checking() then text = t(room.mine() and 'room.checkHost' or 'room.checkGuest') end
        announce('wait', text)
        if not text or (S.floating and S.toast) then return end
        local mid, y = W.pill(text, S.floating and 28 or D.h/2-19, G.clock)
        told = true
        if room.can_force() and not S.floating then
            M.zones.force = {mid-104, y+46, 208, 38}
            W.button('room:force', mid-104, y+46, 208, 38, t('room.force'), room.force,
                {fill='1B1B21', highlight=true, size=16, icon=G.next, width=180})
        end
    end)
    local cut = room.cut and now()-room.cut or 0
    announce('lost', cut > 1 and t('room.lost') or nil)
    if cut > 1 and (visible or cut < 8) then W.pill(t('room.lost'), free or 28, G.unplug) end
    door(visible)
    chat.draw()
    return told
end
-- Whether something here moves by itself.
function M.lively()
    local last = room.messages[#room.messages]
    return room.count() ~= nil or (last ~= nil and now()-last.at < READ+0.5)
end
return M
