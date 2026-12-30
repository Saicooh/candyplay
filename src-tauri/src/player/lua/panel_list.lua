local B = require 'base'
local S = require 'state'
local T = require 'theme'
local W = require 'widgets'
local episode = require 'episode'
local room = require 'room'
local G, cfg = T.G, B.cfg
local t = B.t

local function queue(rows)
    rows[1] = W.section(t('list.queue'), G.queue)
    for i, item in ipairs(S.queue) do
        local buttons = {}
        if i > 1 then buttons[1] = {icon=G.up, name=t('list.up'), fn=function() episode.move(i, -1) end} end
        if i < #S.queue then buttons[#buttons+1] = {icon=G.down, name=t('list.down'), fn=function() episode.move(i, 1) end} end
        buttons[#buttons+1] = {icon=G.close, name=t('list.remove'), size=10, fn=function() episode.unqueue(i) end}
        rows[#rows+1] = W.row('panel:q'..i, item.label, function()
            if not room.on then table.remove(S.queue, i) end
            episode.open({id=item.id, path=item.path})
        end, {h=50, note=item.title ~= '' and item.title or t('list.file'), buttons=buttons, within='panel:q'..i..':'})
    end
    rows[#rows+1] = W.gap
end
local function build(close)
    local rows, current = {}, nil
    if #S.queue > 0 then queue(rows) end
    if #(cfg.episodes or {}) > 0 then rows[#rows+1] = W.section(B.cut(B.session.title, 34), G.list) end
    for _, e in ipairs(cfg.episodes or {}) do
        local id = 'panel:e'..e.id
        if e.now then current = #rows+1 end
        local state = e.now and t('list.playing') or e.missing and t('list.missing') or e.note
        rows[#rows+1] = W.row(id, e.label, function()
            if e.now then return close() end
            if e.missing then return S.say(t('list.unavailable')) end
            episode.open({id=e.id})
        end, {h=50, on=e.now, note=state, within=id..':', buttons=not e.now and not e.missing and {{icon=G.add, name=t('list.add'), fn=function()
            episode.enqueue({id=e.id, label=e.label, title=B.session.title})
            S.say(t('list.added', {label=e.label}))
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
        if first and current and #S.queue == 0 then
            local above = math.min(2, math.max(0, math.floor(W.list_height()/50)-2))
            S.scroll = math.max(0, current-1-above)
        end
    end
    M.list(380, S.rows)
end
