-- What a room adds on top of the video. Names and messages come from other people.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local room = require 'room'
local chat = require 'chat'
local speech = require 'speech'
local G, cfg, now, t = T.G, B.cfg, B.now, B.t
local M = {COLORS={heart='FF5C8A', laugh='FFC83D', wow='B794FF', cry='5AB0FF', fire='FF8A3D', clap='4FD6A8'},
    NAMES={heart=t('room.react.heart'), laugh=t('room.react.laugh'), wow=t('room.react.wow'), cry=t('room.react.cry'),
        fire=t('room.react.fire'), clap=t('room.react.clap')},
    zones={}} -- Where a double click must not change to full screen
local READ = 7 -- Seconds that a message stays

local function light(hex)
    local sum = 0
    for i, part in ipairs({0.2126, 0.7152, 0.0722}) do sum = sum+part*(tonumber(hex:sub(i*2-1, i*2), 16)/255)^2.2 end
    return sum
end
-- Anyone can choose a color, and it has to be readable on this background.
local tones = {}
function M.tone(color, back)
    local key = tostring(color)..back
    if not tones[key] then
        local hex, base = tostring(color):match('^#?(%x%x%x%x%x%x)$') or '9AA0B5', light(back)
        for i = 0, 10 do
            tones[key] = T.mix(hex, base > 0.3 and '000000' or 'FFFFFF', i/10)
            local a, b = light(tones[key]), base
            if (math.max(a, b)+0.05)/(math.min(a, b)+0.05) >= 4 then break end
        end
    end
    return tones[key]
end
local function initial(name)
    local c = B.chars(B.clean(name))[1] or '?'
    -- Lua only knows the capital letters of ASCII.
    return #c == 2 and c:byte() == 195 and c:byte(2) >= 160 and c:byte(2) ~= 183 and '\195'..string.char(c:byte(2)-32) or c:upper()
end
function M.face(x, y, size, person, off)
    local color = (tostring(person.color):match('^#?(%x%x%x%x%x%x)$') or '9AA0B5'):upper()
    if off then color = T.mix(color, T.C.panel, 0.65) end
    local ink = off and T.C.dim or light(color) > 0.3 and '17121A' or 'FFFFFF'
    D.rounded(x-size/2, y-size/2, size, size, size/2, color)
    D.label(x, y-1, initial(person.name), math.floor(size*0.56), ink)
end
function M.off(p) return not p.here or p.player == 'away' end

-- Who is in the room, in the top row. Returns the width it takes from the title.
function M.people(right)
    local people = room.people
    if #people == 0 then return 0 end
    local shown = math.min(#people, D.w < 760 and 3 or 4)
    local rest = #people-shown
    local width = 26+(shown-1)*20+(rest > 0 and 28 or 0)
    local x, y, slow = right-width, 40, room.waiting() ~= nil
    local hover, focused = W.hit('bar:room', x-9, y-20, width+18, 40, function() require('panels').open('room') end,
        t('room.people', {n=#people}))
    if hover then D.rounded(x-9, y-20, width+18, 40, 9, 'FFFFFF', 218) end
    if focused then W.ring(x-9, y-20, width+18, 40, 9) end
    local late = false
    for i, p in ipairs(people) do
        if i > shown then late = late or p.late
        else
            local cx = x+13+(i-1)*20
            D.rounded(cx-15, y-15, 30, 30, 15, slow and p.late and 'FFFFFF' or '17121A')
            M.face(cx, y, 26, p, M.off(p) or room.lost())
        end
    end
    if rest > 0 then D.label(right, y-1, '+'..rest, 15, slow and late and T.C.accent or T.C.dim, 6) end
    if room.mine() and #room.view.knocks > 0 then D.rounded(right-1, y-17, 10, 10, 5, T.C.accent, 0, '17121A', 2) end
    return width+24
end

-- Split a message into the lines that fit, as libass measures them. `lead` is the space taken by the name.
function M.wrap(text, size, wide, limit, lead)
    local chars, lines, from = B.chars(B.clean(text)), {}, 1
    local function fits(to, room, tail)
        return D.advance(table.concat(chars, '', from, to)..(tail or ''), size, T.TEXT) <= room
    end
    while from <= #chars and #lines < limit do
        local space, last = #lines == 0 and wide-lead or wide, #lines == limit-1
        local low, high = from, math.min(#chars, from+120)
        while low < high do
            local mid = math.ceil((low+high)/2)
            if fits(mid, space) then low = mid else high = mid-1 end
        end
        local to = low
        if to < #chars and last then
            while to > from and not fits(to, space, '…') do to = to-1 end
        elseif to < #chars then
            for i = to+1, from+1, -1 do if chars[i] == ' ' then to = i-1; break end end
        end
        lines[#lines+1] = (table.concat(chars, '', from, to):gsub('%s+$', ''))..(last and to < #chars and '…' or '')
        from = to+1
        while chars[from] == ' ' do from = from+1 end
    end
    return lines
end
function M.lay(m, wide, size, limit)
    if m.wide ~= wide or m.size ~= size then
        local lead = D.advance(m.name, size)+8
        m.wide, m.size, m.lines, m.longest = wide, size, M.wrap(m.text, size, wide, limit, lead), 0
        for i, line in ipairs(m.lines) do
            m.longest = math.max(m.longest, D.advance(line, size, T.TEXT)+(i == 1 and lead or 0))
        end
    end
    return m
end
function M.message(x, y, m, high, back)
    D.pair(x, y, m.name..'  ', m.size, m.lines[1] or '', m.size, M.tone(m.color, back), T.C.fg)
    for i = 2, #m.lines do D.label(x, y+(i-1)*high, m.lines[i], m.size, T.C.fg, 4, T.TEXT) end
end
local function messages(visible, active, left)
    if S.panel == 'room' or left < 200 then return false end
    local bar = T.skin.bar and 10 or 0
    -- Lifted subtitles reach higher than hidden controls.
    local lifted = visible and D.h >= 520 and tonumber(mp.get_property('sid'))
    local y = D.h-(S.floating and (active and 42 or 16) or chat.on and 82 or lifted and 246+bar or 112+bar)
    local top, wide, at = S.floating and 58 or 76, math.min(340, left-60, D.w*0.5), now()
    local fading, count = false, 0
    for i = #room.messages, 1, -1 do
        local m = room.messages[i]
        local rest = m.at+READ-at
        if rest <= 0 or count == (S.floating and 2 or 4) then break end
        M.lay(m, wide, 17, 3)
        local high = #m.lines*22+13
        if y-high < top then break end
        local share = cfg.reducedMotion and 1 or math.min(1, rest/0.4, (at-m.at)/0.12+0.2)
        D.opacity, fading = share, fading or share < 1
        D.rounded(28, y-high, m.longest+24, high, 9, T.C.panel, 40)
        M.message(40, y-high+17, m, 22, T.C.panel)
        y, count = y-high-6, count+1
    end
    D.opacity = 1
    return fading
end

local LIFE, PITCH = 3, 42
-- Reactions rise in columns and wait for the previous one to leave room. Without motion each one keeps its place.
local function reactions(skip, right)
    local list, at, still = room.reactions, now(), cfg.reducedMotion
    if #list == 0 then return false end
    local base = S.floating and D.h-60 or chat.on and D.h-130 or D.h-(skip and 200 or 160)
    local travel = math.max(PITCH, math.min(250, base-(S.floating and 60 or 90)))
    local columns, rows = right < 860 and 1 or 2, still and math.floor(travel/PITCH) or 1
    local gap = still and LIFE or LIFE*PITCH/travel
    for i = #list, 1, -1 do if list[i].start and at-list[i].start >= LIFE then table.remove(list, i) end end
    local last = {}
    for _, r in ipairs(list) do if r.start then last[r.slot] = math.max(last[r.slot] or 0, r.start) end end
    local waiting = 0
    for i = 1, #list do
        local r = list[i]
        for slot = 0, not r.start and columns*rows-1 or -1 do
            if not last[slot] or at-last[slot] >= gap then
                r.slot, r.start, last[slot] = slot, at, at
                break
            end
        end
        if not r.start then waiting = waiting+1 end
    end
    -- With many people reacting, late ones would arrive when the scene is over.
    for i = #list, 1, -1 do if waiting > 6 and not list[i].start then table.remove(list, i); waiting = waiting-1 end end
    for _, r in ipairs(list) do
        local age = r.start and at-r.start
        if age then
            local column, row = r.slot%columns, math.floor(r.slot/columns)
            local wide = D.advance(r.name, 15)+52
            local x = right-column*156-wide
            local y = base-(still and row*PITCH or travel*age/LIFE)
            D.opacity = math.min(1, (age+0.03)/0.15, (LIFE-age)/0.5)
            D.rounded(x, y-17, wide, 34, 17, T.C.panel, 50)
            D.glyph(x+20, y, G[r.kind], 24, M.COLORS[r.kind])
            D.label(x+38, y-1, r.name, 15, M.tone(r.color, T.C.panel), 4)
        end
    end
    D.opacity = 1
    return not still
end
-- Goes under the panels. Returns whether something is moving.
function M.behind(visible, active, skip)
    local moving = false
    T.with(T.over, function()
        local card = S.card and S.card.kind ~= 'stopped'
        local right = S.panel and (W.beside or D.w-420)-14 or card and D.w-376 or D.w-30
        moving = messages(visible, active, right)
        moving = reactions(skip, right) or moving
    end)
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
    M.face(x+32, y+36, 32, k)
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
    return room.count() ~= nil or #room.reactions > 0 or (last ~= nil and now()-last.at < READ+0.5)
end
return M
