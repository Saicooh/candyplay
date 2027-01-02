local B = require 'base'
local S = require 'state'
local T = require 'theme'
local W = require 'widgets'
local episode = require 'episode'
local room = require 'room'
local G, cfg = T.G, B.cfg
local t = B.t

local expanded
local function details(item)
    local availability = room.view.availability or {}
    local have, confirmed, people = 0, 0, {}
    for _, p in ipairs(room.people) do
        if p.here then
            local files = availability[p.id]
            local name = p == room.me and t('room.you', {name=p.name}) or p.name
            local ready = files and B.contains(files, item.target.entry)
            if files then confirmed = confirmed+1 end
            if ready then have = have+1 end
            people[#people+1] = {name=name, text=not files and t('room.unknown')
                or ready and t('room.available') or t('room.state.missing')}
        end
    end
    local total = #people
    local count = t('room.copies', {have=have, total=total})..(confirmed < total and '…' or '')
    return t('room.queuedBy', {name=item.name})..'  ·  '..count, people
end
local function queue(rows, items)
    rows[1] = W.section(t(room.on and 'room.queue' or 'list.queue'), G.queue)
    for i, item in ipairs(items) do
        local target = item.target
        local id = 'panel:q'..(target and target.entry or i)
        local label, note, people = item.label, item.title ~= '' and item.title or t('list.file')
        local buttons = {}
        if target then
            label = item.label..'  ·  '..item.title
            note, people = details(item)
            buttons[1] = {id=id..':info', icon=G.info, name=t('room.copiesHint'), size=13, fn=function()
                expanded = expanded ~= id and id or nil
                S.rows, S.dirty = nil, true
            end}
        end
        local function move(step)
            if target then return room.edit('move', target, i+step-1) end
            episode.move(i, step)
        end
        if not room.on or room.editable() then
            -- At the end of the queue "remove" moves into the old slot of "down".
            -- Keep keyboard focus tied to the action, not the position.
            if i > 1 then buttons[#buttons+1] = {id=id..':up', icon=G.up, name=t('list.up'), fn=function() move(-1) end} end
            if i < #items then buttons[#buttons+1] = {id=id..':down', icon=G.down, name=t('list.down'), fn=function() move(1) end} end
            buttons[#buttons+1] = {id=id..':remove', icon=G.close, name=t('list.remove'), size=10, fn=function()
                if target then return room.edit('remove', target) end
                episode.unqueue(i)
            end}
        end
        if target and ((i == 1 and S.focus == id..':up') or (i == #items and S.focus == id..':down')) then
            S.focus = id..':info'
        end
        rows[#rows+1] = W.row(id, label, function()
            if target then return room.pick(target) end
            if not room.on then table.remove(S.queue, i) end
            episode.open({id=item.id, path=item.path})
        end, {h=50, note=note, buttons=buttons, within=id..':'})
        if people and expanded == id then
            for j, p in ipairs(people) do rows[#rows+1] = W.fact(p.name, p.text, id..':copy'..j) end
            rows[#rows+1] = W.gap
        end
    end
    rows[#rows+1] = W.gap
end
local function build(close)
    local rows, current = {}, nil
    local items = episode.queue()
    if #items > 0 then queue(rows, items) end
    local add = not room.on or room.editable()
    if #(cfg.episodes or {}) > 0 then rows[#rows+1] = W.section(B.cut(B.session.title, 34), G.list) end
    for _, e in ipairs(cfg.episodes or {}) do
        local id = 'panel:e'..e.id
        if e.now then current = #rows+1 end
        local state = e.now and t('list.playing') or e.missing and t('list.missing') or e.note
        rows[#rows+1] = W.row(id, e.label, function()
            if e.now then return close() end
            if e.missing then return S.say(t('list.unavailable')) end
            episode.open({id=e.id})
        end, {h=50, on=e.now, note=state, within=id..':', buttons=add and not e.now and not e.missing and {{icon=G.add, name=t(room.on and 'room.add' or 'list.add'), fn=function()
            episode.enqueue({id=e.id, label=e.label, title=B.session.title})
            if not room.on then S.say(t('list.added', {label=e.label})) end
        end}} or nil})
    end
    if #rows == 0 then rows[1] = W.fact(t('list.empty'), '') end
    return rows, current
end
return function(M)
    if not S.rows then
        local first = S.scroll == 0
        local current
        S.rows, current = build(M.close)
        if first and current and #episode.queue() == 0 then
            local above = math.min(2, math.max(0, math.floor(W.list_height()/50)-2))
            S.scroll = math.max(0, current-1-above)
        end
    end
    M.list(room.on and 416 or 380, S.rows)
end
