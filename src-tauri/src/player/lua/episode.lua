local B = require 'base'
local S = require 'state'
local room = require 'room'
local cfg, session = B.cfg, B.session
local t = B.t
local M = {}

function M.queue() return room.on and room.queue or S.queue end
function M.upcoming()
    local first = M.queue()[1]
    if first then return {label=first.label, title=first.title, target=first.target or {id=first.id, path=first.path}, queued=true} end
    local item = S.ended and cfg.autoNext and cfg.autoTarget or cfg.next
    if item then return {label=item.label, title=session.title, gap=item.gap, target={id=item.id}} end
end
function M.open(target)
    -- In a room, Rust answers with the episode for everybody, and then this player closes.
    if room.on then return room.pick(target) end
    if target.entry then return end
    S.open = target
    S.quit()
end
function M.go_next()
    if S.timer and S.timer.deadline and S.timer.deadline <= os.time() then
        return require('comfort').fire()
    end
    local up = M.upcoming()
    if not up then return end
    if up.queued and not room.on then table.remove(S.queue, 1) end
    M.open(up.target)
end
-- Only one player of the room starts the next episode by itself.
function M.arm(changed)
    local card, up = S.card, M.upcoming()
    if not card then return end
    if not card.done then
        -- A queue entry supersedes the confirmation for a missing episode in this season.
        if card.kind == 'next' and card.gap and up and up.queued then S.card = nil end
        return
    end
    -- Editing the queue during the credits can change the card itself.
    card.kind, card.gap = up and 'next' or 'last', up and up.gap ~= nil
    if changed then card.till = nil end
    local ready = not room.on or (room.leads() and not room.lost() and room.phase() == 'playing'
        and not room.returning and (not room.view.media or room.view.media == cfg.room))
    if not up or not ready or card.held or up.gap or not (cfg.autoNext or up.queued) then card.till = nil
    else
        -- An offset can bring this player to the end while everyone else is still watching.
        local finish = room.offset() > 0 and room.ends_at
        card.till = math.max(card.till or B.now()+8, finish and finish+8 or 0)
    end
    S.dirty = true
end
function M.next()
    if room.blocked() then return end
    local up = M.upcoming()
    if not up then return S.say(t('list.last')) end
    if up.gap then
        S.card = {kind='next', gap=true, resume=not S.pause and not room.on}
        S.dirty = true
        if not room.on then mp.set_property_bool('pause', true) end
    else M.go_next() end
end
function M.previous()
    if room.blocked() then return end
    if S.position > 5 then return mp.commandv('seek', 0, 'absolute+exact') end
    if cfg.previous then M.open({id=cfg.previous}) else S.say(t('list.first')) end
end

function M.enqueue(item)
    if room.on then return room.edit('add', item) end
    S.queue[#S.queue+1] = item
    S.rows = nil
    S.save()
end
function M.move(i, step)
    if room.on then return end
    local j = i+step
    if not S.queue[j] or not S.queue[i] then return end
    S.queue[i], S.queue[j] = S.queue[j], S.queue[i]
    S.rows = nil
    S.save()
end
function M.unqueue(i)
    if room.on then return end
    table.remove(S.queue, i)
    S.rows = nil
    S.save()
end
-- Transfer dropped videos from mpv's playlist to the Candyplay queue.
mp.observe_property('playlist-count', 'number', function(_, count)
    if not count or count < 2 then return end
    local list = mp.get_property_native('playlist', {})
    local added = 0
    for i = 2, #list do
        local path = list[i].filename
        if not room.on and not list[i]['playlist-path'] and path:match('%.%w+$') then
            M.enqueue({path=path, label=B.filename(path), title=''})
            added = added+1
        end
    end
    for i = #list, 2, -1 do mp.commandv('playlist-remove', i-1) end
    if room.on then S.say(t('room.onlyLibrary'), 3)
    elseif added > 0 then S.say(t('list.videosAdded', {n=added}), 2.5) end
end)

local function interrupted()
    S.live = false
    S.card = {kind='stopped', at=S.position, reason=t('stopped.early')}
    S.dirty = true
    S.save()
    -- Show the interruption notice before probing a potentially unresponsive share.
    mp.add_timeout(0.1, function()
        if S.card and S.card.kind == 'stopped' and not B.util.file_info(session.path) then
            S.card.reason = t('stopped.offline', {folder=session.folder})
            S.dirty = true
        end
    end)
end
function M.retry()
    local at = S.card.at
    S.card = nil
    S.say(t('stopped.retrying'), 4)
    if not room.on then mp.set_property_bool('pause', false) end
    mp.command_native({name='loadfile', url=session.path, flags='replace', options={start=string.format('%.3f', at)}})
end
local refreshed
mp.register_script_message('candy-autoplay', function(data)
    refreshed = B.util.parse_json(data)
end)
local function refresh_target()
    if not cfg.guideToken or cfg.private then return end
    local update = refreshed
    if not update then return end
    if not update.id then
        cfg.autoNext, cfg.autoTarget = false, nil
        return
    end
    -- Only allow a later, available episode from the current season.
    local after = false
    for _, item in ipairs(cfg.episodes or {}) do
        if after and item.id == update.id and not item.missing then
            cfg.autoNext, cfg.autoTarget = true, item
            return
        end
        if item.now then after = true end
    end
end
local function finished()
    -- A network interruption can also trigger EOF. Check the position against the duration.
    local margin = math.min(math.max(5, S.duration*0.02), S.duration*0.1)
    if S.duration <= 0 or S.position < S.duration-margin then return interrupted() end
    refresh_target()
    S.ended = true
    S.save()
    local up = M.upcoming()
    if S.timer and (not S.timer.deadline or S.timer.deadline <= os.time()) then
        return require('comfort').fire()
    end
    if not up and not room.on then
        if S.timer then return mp.set_property_bool('pause',true) end
        return S.quit()
    end
    require('panels').close()
    S.card = {kind=up and 'next' or 'last', gap=up and up.gap ~= nil, done=true}
    S.dirty = true
    M.arm()
end
mp.observe_property('eof-reached', 'bool', function(_, v)
    local card = S.card
    if not room.on then
        if v == false and S.ended and not card then S.ended=false end
        if v and S.ready and not card and not S.compare then finished() end
    elseif v and S.ready and (not card or (card.kind == 'next' and not card.done)) then finished()
    -- Someone took the room back to an earlier point.
    -- When mpv closes there is no value, and the episode is still over.
    elseif v == false and card and card.done then
        S.card, S.ended, S.dirty = nil, false, true
        S.save()
    end
end)
mp.register_event('end-file', function(e)
    S.live = false
    if e.reason == 'error' then
        if not S.ready then return mp.commandv('quit', 2) end
        interrupted()
    end
end)
mp.register_event('playback-restart', function()
    S.live = true
    -- A paused seek may produce no further position updates.
    S.moved(mp.get_property_number('time-pos', S.position))
    S.dirty = true
    if S.ready then S.save() end
end)
return M
