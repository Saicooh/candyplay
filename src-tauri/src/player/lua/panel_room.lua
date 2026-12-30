local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local room = require 'room'
local company = require 'room_screen'
local chat = require 'chat'
local G = T.G
local t = B.t
local WIDTH, RECENT = 380, 4
-- Whether to show the whole conversation, until the panel closes, and where it ends.
local all, opened, bottom = false, nil, nil

local function state(p)
    if not p.here then return t('room.state.offline') end
    if p.match == 'missing' then return t('room.state.missing') end
    if p.player == 'away' then return t('room.state.away') end
    if p.player == 'loading' then return t('room.state.loading') end
    return t(p.match == 'different' and 'room.state.different' or 'room.state.watching')
end
local function person(p, i, h)
    local me, host, text = p.id == room.view.me, p.id == room.view.host, state(p)
    local name = me and t('room.you', {name=p.name}) or p.name
    local id = 'panel:p'..i
    local spoken = name..', '..text..(host and ', '..t('room.host') or '')
    return {h=h, id=id, fn=function() end, name=spoken, draw=function(x, y, a)
        local C, mid = T.C, y+h/2-1
        local _, focused = W.hit(id, x+12, mid-17, a-24, 34, function() end, spoken)
        if focused then W.ring(x+14, mid-14, a-28, 28, 6) end
        local off = company.off(p)
        company.face(x+37, mid, 26, p, off)
        local fitted = B.fit(name, 25)
        D.label(x+60, mid-1, fitted, 17, off and C.dim or C.fg, 4)
        if host then D.glyph(x+60+D.advance(fitted, 17)+14, mid-1, G.crown, 16, C.accent) end
        D.label(x+a-24, mid-1, text, 15, p.late and C.accent or C.dim, 6, T.TEXT)
    end}
end
local function knock(k, i)
    return W.row('panel:k'..i, t('room.knock', {name=k.name}), function() end, {h=40, icon=G.bell, within='panel:k'..i..':', buttons={
            {icon=G.check, size=14, name=t('room.admitName', {name=k.name}), fn=function() room.answer(k.id, true) end},
            {icon=G.close, name=t('room.denyName', {name=k.name}), fn=function() room.answer(k.id, false) end}}})
end
local function message(m, i)
    local lines = company.wrap(m.text, 16, WIDTH-48, 14, D.advance(m.name, 16)+8)
    local copy = {name=m.name, color=m.color, size=16, lines=lines}
    local id = 'panel:m'..i
    return {h=#lines*21+9, id=id, fn=function() end, name=m.name..': '..m.text, draw=function(x, y, a, r)
        local _, focused = W.hit(id, x+12, y, a-24, r.h-2, r.fn, r.name)
        if focused then W.ring(x+14, y+2, a-28, r.h-6, 6) end
        company.message(x+24, y+14, copy, 21, T.C.panel)
    end}
end
local function build()
    local v, rows = room.view, {}
    local function add(row) rows[#rows+1] = row end
    if room.mine() and #v.knocks > 0 then
        for i, k in ipairs(v.knocks) do add(knock(k, i)) end
        add(W.gap)
    end
    -- Keep the conversation in sight when there are many people.
    local high = (#room.people > 4 or D.h < 520) and 32 or 38
    for i, p in ipairs(room.people) do add(person(p, i, high)) end
    if v.link and v.link ~= '' then
        add(W.row('panel:invite', t('room.copy'), room.invite, {icon=G.copy, h=v.code ~= '' and 50 or 36, note=v.code ~= '' and v.code or nil}))
    end
    add(W.gap)
    local key = B.cfg.keys.chat
    add(W.row('panel:write', t('room.write'), chat.open, {h=36, icon=G.message, value=key and key ~= '' and B.keyname(key) or nil}))
    local list = room.messages
    local from = all and 1 or math.max(1, #list-RECENT+1)
    if from > 1 then
        add(W.row('panel:earlier', t('room.earlier', {n=from-1}), function()
            all, S.rows, bottom, S.focus = true, nil, S.scroll, nil
        end, {icon=G.up, h=36}))
    end
    for i = from, #list do add(message(list[i], i)) end
    if #list == 0 then add({h=30, draw=function(x, y) D.label(x+24, y+12, t('room.empty'), 15, T.C.dim, 4, T.TEXT) end}) end
    return rows
end
local function foot(x, y, a)
    local C, wide = T.C, (a-48-5*6)/6
    for i, kind in ipairs(room.KINDS) do
        local left = x+24+(i-1)*(wide+6)
        W.button('panel:react-'..kind, left, y-20, wide, 38, '', function() room.react(kind) end,
            {icon=G[kind], size=18, fill=C.soft, color=company.tone(company.COLORS[kind], C.soft), name=company.NAMES[kind]..', '..i})
        if room.free(tostring(i)) then D.label(left+wide-9, y+10, tostring(i), 11, C.dim) end
    end
end
return function(P)
    if not room.view then return P.list(WIDTH, {W.fact(t('room.connecting'), '')}) end
    if S.opened_at ~= opened then opened, all, bottom = S.opened_at, false, nil end
    if not S.rows then S.rows = build() end
    -- Follow the conversation unless the person has gone back to read.
    local follow = all and not S.focus and S.scroll == bottom
    if follow then S.scroll = math.huge end
    P.list(WIDTH, S.rows, foot)
    if follow then bottom = S.scroll end
end
