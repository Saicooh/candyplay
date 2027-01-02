local B = require 'base'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local S = require 'state'
local room = require 'room'
local people = require 'people'
local G = T.G
local t = B.t

local function state(p)
    if not p.here then return t('room.state.offline') end
    if p.match == 'missing' then return t('room.state.missing') end
    if p.player == 'away' then return t('room.state.away') end
    if p.player == 'loading' then return t('room.state.loading') end
    return t(p.match == 'different' and 'room.state.different' or 'room.state.watching')
end
local function person(p, i, h)
    local host, text = p.id == room.view.host, state(p)
    local name = p == room.me and t('room.you', {name=p.name}) or p.name
    local id = 'panel:p'..i
    local spoken = name..', '..text..(host and ', '..t('room.host') or '')
    return {h=h, id=id, fn=function() end, name=spoken, draw=function(x, y, a)
        local C, mid = T.C, y+h/2-1
        local _, focused = W.hit(id, x+12, y, a-24, h-2, function() end, spoken)
        if focused then W.ring(x+14, y+2, a-28, h-6, 8) end
        local off, big = people.off(p), h > 44
        people.face(x+(big and 43 or 38), mid, big and 34 or 26, p, off)
        local left = x+(big and 72 or 62)
        local fitted = B.fit(name, big and 28 or 20)
        D.label(left, big and mid-9 or mid-1, fitted, 17, off and C.dim or C.fg, 4)
        if host then D.glyph(left+D.advance(fitted, 17)+14, big and mid-9 or mid-1, G.crown, 16, C.accent) end
        local color = p.late and C.accent or C.dim
        if big then D.label(left, mid+11, text, 14, color, 4, T.TEXT)
        else D.label(x+a-24, mid-1, text, 15, color, 6, T.TEXT) end
    end}
end
local function knock(k, i)
    return W.row('panel:k'..i, t('room.knock', {name=k.name}), function() end, {h=40, icon=G.bell, within='panel:k'..i..':', buttons={
            {icon=G.check, size=14, name=t('room.admitName', {name=k.name}), fn=function() room.answer(k.id, true) end},
            {icon=G.close, name=t('room.denyName', {name=k.name}), fn=function() room.answer(k.id, false) end}}})
end
local function offset()
    local controls = {}
    for i, step in ipairs({-1, -0.1, 0, 0.1, 1}) do
        local text = step == 0 and '' or t('units.seconds', {n=B.decimal('%+g', step)})
        local name = step == 0 and t('room.reset') or t('room.offset')..' '..text
        controls[i] = {id='panel:offset:'..i, name=name, text=text, fn=function() room.adjust(step) end}
    end
    return {h=44, within='panel:offset:', controls=controls, draw=function(x, y, a)
        local left, width = x+24, (a-48-24-38)/4
        for i, button in ipairs(controls) do
            local w = i == 3 and 38 or width
            W.button(button.id, left, y+4, w, 34, button.text, button.fn,
                {size=15, fill=T.C.soft, icon=i == 3 and G.retry or nil, name=button.name})
            left = left+w+6
        end
    end}
end
local function build()
    local v, rows = room.view, {}
    local function add(row) rows[#rows+1] = row end
    if room.mine() and #v.knocks > 0 then
        for i, k in ipairs(v.knocks) do add(knock(k, i)) end
        add(W.gap)
    end
    if v.can and v.undo and not v.lost then
        add(W.row('panel:undo', t('room.undo'), function() room.undo(v.undo, v.media) end, {h=40, icon=G.undo}))
    end
    if v.offset ~= nil then
        add(W.fact(t('room.offset'), B.seconds(room.offset()), 'panel:offset'))
        add(offset())
        add(W.gap)
    end
    local high = (#room.people > 6 or D.h < 520) and 38 or 54
    for i, p in ipairs(room.people) do add(person(p, i, high)) end
    if v.code and v.code ~= '' then
        add(W.gap)
        add(W.row('panel:invite', t('room.copy'), room.invite, {icon=G.copy, h=50, note=v.code}))
    end
    return rows
end
return function(P)
    if not room.view then return P.list(340, {W.fact(t('room.connecting'), '')}) end
    if not S.rows then S.rows = build() end
    P.list(368, S.rows)
end
