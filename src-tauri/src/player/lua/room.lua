-- Watching with other people. Rust talks to the server and moves mpv. This keeps the last view of the
-- room, says what the others did and answers the questions of the controls.
local B = require 'base'
local S = require 'state'
local speech = require 'speech'
local floats = require 'floats'
local people = require 'people'
local E = require 'emoji'
local cfg, now, t = B.cfg, B.now, B.t
-- `messages` has what was said, the reactions and who came and went. `unread` is for the button of the chat.
local M = {on=cfg.room ~= nil, people={}, waited={}, messages={}, unread=0, queue={},
    KINDS={'heart', 'laugh', 'wow', 'cry', 'fire', 'clap'}} -- One for each key, unless the person has chosen others
local function choose(kinds)
    if type(kinds) ~= 'table' or #kinds ~= #M.KINDS then return end
    for _, kind in ipairs(kinds) do if not E.has(kind) then return end end
    M.KINDS, S.dirty = kinds, true
end
choose(cfg.reactions)
-- Puts one in a key. If it already had another, they swap. The window saves them.
function M.put(at, kind)
    local kinds = {}
    for i, k in ipairs(M.KINDS) do kinds[i] = i == at and kind or k == kind and M.KINDS[at] or k end
    choose(kinds)
    mp.commandv('script-message', 'candy-ask', B.util.format_json({type='reactions', kinds=kinds}))
end
local OPENING = 8  -- Seconds to give the others before letting the person choose again
local HISTORY = 150
local view

-- mpv also runs a shortcut when a message has its name, so no shortcut can be called like this one.
local function send(message) mp.commandv('script-message', 'candy-ask', B.util.format_json(message)) end
-- Holding a key repeats the same notice. Extend it instead of reading it again.
local function say(text, seconds)
    if S.toast and S.toast.text == text then S.toast.till = now()+seconds else S.say(text, seconds) end
end
local function join(names)
    local n = #names
    if n < 2 then return names[1] or '?' end
    local rest = n > 3 and t('room.others', {n=n-2}) or names[n]
    return t('room.and', {a=table.concat(names, ', ', 1, n > 3 and 2 or n-1), b=rest})
end
local function host() return M.host and M.host.name or '?' end

function M.mine() return view ~= nil and view.host == view.me end
function M.phase() return view and view.phase end
function M.lost() return M.on and view ~= nil and view.lost == true end
function M.leads() return not M.on or (view ~= nil and view.lead == true) end
-- While the room waits, Rust keeps mpv paused and the pause button gives up the wait.
function M.still() return S.pause and not (M.on and view and view.phase == 'waiting') end
function M.denied() return M.on and view ~= nil and not view.can end
function M.blocked()
    if not M.denied() then return false end
    say(t('room.hostControls', {name=host()}), 2.5)
    return true
end
-- What moves the video only for one person has no place in a room.
function M.shared()
    if M.on then say(t('room.shared'), 3.5) end
    return M.on
end
local function connected()
    if not M.lost() then return true end
    say(t('room.offline'), 2.5)
    return false
end

-- A room entry is never a local library id. Keep its revision with the row, in case someone
-- changes the queue between drawing a control and pressing it.
local function queue(v)
    local items = {}
    for i, entry in ipairs(v.queue or {}) do
        local e = entry.episode
        local label = t(e.season == 0 and 'room.special' or 'room.episode', {season=e.season, n=e.episode})
        items[i] = {label=label, title=B.clean(e.title), name=B.fit(entry.name, 18),
            target={entry=entry.id, revision=v.revision, media=v.media}}
    end
    return items
end
function M.editable()
    return view and view.queue and not M.lost() and (M.mine() or view.editors == 'everyone')
end
function M.current(target)
    if view and target.revision == view.revision and target.media == view.media then return true end
    say(t('room.stale'), 3)
    return false
end
function M.edit(kind, target, index)
    if not M.editable() then return end
    if kind == 'add' then
        if #M.queue >= 32 then return say(t('room.queueFull'), 3) end
        send({type='add', id=target.id})
    elseif M.current(target) then
        send({type=kind, id=target.entry, revision=target.revision, index=index})
    end
end
local picked, moved
function M.opening() return picked ~= nil and now()-picked < OPENING end
function M.pick(target)
    -- Two people press "next" almost at once, and only one episode has to go by.
    if not view or (view.media and view.media ~= cfg.room) or (moved and now()-moved < 2) then return end
    if M.blocked() or M.opening() or not connected() then return end
    if target.entry then
        if not M.current(target) then return end
        send({type='advance', id=target.entry, revision=target.revision, after=target.media})
    elseif target.id then send({type='pick', id=target.id})
    else return S.say(t('room.onlyLibrary'), 3) end
    picked = now()
    S.say(t('room.opening'), 3)
end

function M.undo(action, media)
    if not view or M.blocked() or not connected() then return end
    if not action or action ~= view.undo or media ~= view.media or media ~= cfg.room then return say(t('room.stale'), 3) end
    -- Don't send an automatic advance while the room is processing this jump.
    if S.card and S.card.done then S.card.till, S.card.held = nil, true end
    send({type='undo', action=action, media=media})
    S.undo = nil
    S.wake()
end

-- Only Rust moves the local player, so mpv won't report an offset adjustment as a shared seek.
-- Count quick successive presses even before the previous answer arrives.
local adjusting
function M.offset()
    return adjusting and adjusting.value or (view and view.offset) or 0
end
function M.adjust(step)
    if not view or not connected() then return end
    local v = step == 0 and 0 or math.floor((M.offset()+step)*10+0.5)/10
    v = math.min(600, math.max(-600, v))
    adjusting = {value=v, untilTime=now()+1}
    send({type='offset', seconds=v})
    S.rows, S.dirty = nil, true
    speech.tell(t('room.offset')..', '..B.seconds(v))
end

local asked, asking
local function settle()
    if asked and (now() > asked.till or (view and math.abs(view.rate-asked.rate) < 1e-4)) then asked = nil end
    if view and not asked then S.speed = view.rate end
end
-- A drag changes the speed many times a second. Only the last one is for the others.
function M.rate(rate)
    if not connected() then return false end
    S.speed, asked = rate, {rate=rate, till=now()+3}
    if asking then asking:kill() end
    asking = mp.add_timeout(0.25, function()
        asking = nil
        if M.on then send({type='rate', rate=rate}) end
    end)
    return true
end

local waiting_since, forced, count_at
local shown_wait = 0.6 -- Every jump makes the room wait a moment
function M.waiting()
    if M.returning then return t('room.returning', {names=M.returning}) end
    if not waiting_since or now()-waiting_since < shown_wait then return end
    if #M.waited > 0 then return t('room.waiting', {names=join(M.waited)}) end
    if view.waiting[1] then return t('room.waitingYou'), true end
    return t('room.waitingAll')
end
function M.can_force()
    return waiting_since ~= nil and #M.waited > 0 and M.mine() and now()-waiting_since >= 4 and (not forced or now()-forced > 3)
end
function M.force()
    forced = now()
    send({type='force'})
end
function M.count()
    local left = count_at and count_at-now() or 0
    return left > 0 and left or nil
end
function M.checking() return view and view.check and view.phase ~= 'playing' and view.phase ~= 'waiting' end

-- The server takes six messages or reactions at once and then one per second. Stay below it.
local BURST = 5
local tokens, filled = BURST, now()
local function refill()
    local at = now()
    tokens, filled = math.min(BURST, tokens+at-filled), at
end
function M.say(text)
    if not connected() then return false end
    refill()
    if tokens < 1 then
        say(t('room.slow'), 2)
        return false
    end
    tokens = tokens-1
    send({type='say', text=text})
    return true
end
local function remember(m)
    M.messages[#M.messages+1] = m
    if #M.messages > HISTORY then table.remove(M.messages, 1) end
    S.dirty = true
end
local function reacted(kind, from, name, color, times, mine)
    floats.add(kind, {id=from, name=not mine and B.fit(name, 18) or nil, color=color}, times)
    local last = M.messages[#M.messages]
    if last and last.react == kind and last.from == from and now()-last.at < 8 then
        last.times, last.at, S.dirty = last.times+times, now(), true
    else remember({react=kind, times=times, from=from, name=B.fit(name, 18), color=color, mine=mine, at=now(), stamp=os.time()}) end
end
-- Whoever presses many times sees them all at once. The others receive them together, a message per second at
-- most, and one is always left for what the person writes.
local TAP, TIMES = 0.07, 20
local pending, delivery, tapped = {}, nil, nil
local function deliver()
    delivery = nil
    if not M.on or M.lost() then pending = {}; return end
    refill()
    while pending[1] and tokens >= 2 do
        tokens = tokens-1
        send(table.remove(pending, 1))
    end
    if pending[1] then delivery = mp.add_timeout(math.max(0.05, 2-tokens), deliver) end
end
function M.react(kind)
    local at = now()
    -- Holding the key makes a stream of them.
    if (tapped and at-tapped < TAP) or not connected() then return end
    tapped = at
    local me = M.me or {name='?'}
    reacted(kind, view.me, me.name, me.color, 1, true)
    for _, r in ipairs(pending) do
        if r.kind == kind and r.times < TIMES then r.times = r.times+1; return end
    end
    if #pending >= #M.KINDS then return end
    pending[#pending+1] = {type='react', kind=kind, times=1}
    if not delivery then deliver() end
end
-- The person's own shortcuts come before the ones that a room adds.
function M.free(key)
    for _, used in pairs(cfg.keys) do if used == key then return false end end
    return true
end
function M.answer(id, admit)
    send({type=admit and 'admit' or 'deny', id=id})
    -- Don't leave the buttons there until the server answers.
    for i, k in ipairs(view.knocks) do if k.id == id then table.remove(view.knocks, i); break end end
    S.rows, S.dirty = nil, true
end
function M.invite()
    local code = view and view.code or ''
    mp.set_property('clipboard/text', code)
    if code ~= '' and mp.get_property('clipboard/text') == code then S.say(t('room.copied'), 2)
    else S.say(t('room.notCopied', {code=code}), 8) end
end

-- What the pill is saying about the others, to add to it while it can still be read.
local telling, pill = {}, nil
local function tell(events)
    if #events == 0 then return end
    if not pill or S.toast ~= pill then telling = {} end
    for _, e in ipairs(events) do
        for i, old in ipairs(telling) do
            if old.key == e.key then
                table.remove(telling, i)
                for j = e.names and #old.names or 0, 1, -1 do
                    if not B.contains(e.names, old.names[j]) then table.insert(e.names, 1, old.names[j]) end
                end
                break
            end
        end
        telling[#telling+1] = e
    end
    while #telling > 2 do table.remove(telling, 1) end
    local texts = {}
    for i, e in ipairs(telling) do
        local key = 'room.'..e.key
        texts[i] = e.names and t(key, {names=join(e.names), n=#e.names}) or e.text
    end
    S.say(table.concat(texts, '  ·  '), 3.5)
    pill = S.toast
end
local function jump(last, name)
    local to, from = last.position or 0, last.from or last.position or 0
    local limit = S.duration > 0 and S.duration-1 or math.huge
    -- The room's clock goes on after the end of the file.
    if S.duration > 0 then from = math.min(from, S.duration) end
    for _, s in ipairs(require('marks').all()) do
        if from >= s.from-1 and from < s.to and (math.abs(to-s.to) < 1 or (to >= limit and s.to >= limit)) then
            local key = 'room.skipped.'..s.kind.id
            return t(key, {name=name})
        end
    end
    local d = math.floor(math.abs(to-from)+0.5)
    if d == 0 or d > 60 then return t('room.jumped', {name=name, time=B.clock(to)}) end
    return t(to > from and 'room.forward' or 'room.back', {name=name, n=d})
end
local function action(last, name)
    if last.kind == 'seek' then return jump(last, name) end
    if last.kind == 'pause' then return t('room.paused', {name=name, time=B.clock(last.position or S.position)}) end
    if last.kind == 'rate' then return t('room.rated', {name=name, rate=B.rate(view.rate)}) end
    if last.kind == 'play' then return t('room.resumed', {name=name}) end
    if last.kind == 'media' then return t('room.changed', {name=name}) end
    if last.kind == 'stall' then return t('room.stalled', {name=name}) end
end
local function changes(old, known, people)
    local v, events = view, {}
    local last = v.last
    local fresh = last and last.n ~= (old.last and old.last.n)
    local someone = fresh and last.by and last.by ~= v.me and (people[last.by] or known[last.by])
    local text = someone and action(last, someone.name)
    if text then events[1] = {key='action', text=text} end
    local groups = {joined={}, left={}, closed={}}
    for _, p in ipairs(M.people) do
        local before = known[p.id]
        if p.id == v.me then
        elseif not before then table.insert(groups.joined, p.name)
        elseif p.here and p.player == 'away' and before.player ~= 'away' and not S.ended then table.insert(groups.closed, p.name) end
    end
    for _, p in ipairs(old.people) do
        if p.id ~= v.me and not people[p.id] then table.insert(groups.left, p.name) end
    end
    for _, kind in ipairs({'joined', 'closed', 'left'}) do
        local names, key = groups[kind], 'room.'..kind
        if #names > 0 then
            events[#events+1] = {key=kind, names=names}
            if kind ~= 'closed' then remember({note=t(key, {names=join(names), n=#names}), at=now(), stamp=os.time()}) end
        end
    end
    if v.host ~= old.host then
        events[#events+1] = {key='host', text=M.mine() and t('room.hostYou') or t('room.hostNow', {name=host()})}
    elseif v.can ~= old.can then
        events[#events+1] = {key='host', text=v.can and t('room.everyone') or t('room.hostControls', {name=host()})}
    end
    return events, fresh
end

local known, knocked = {}, {}
local function receive(v)
    local old = view
    v.people, v.waiting, v.knocks = v.people or {}, v.waiting or {}, v.knocks or {}
    view = v
    M.view, M.people, M.waited = v, {}, {}
    local first = M.queue[1] and M.queue[1].target.entry
    M.queue = queue(v)
    M.ends_at = v.endsIn and now()+v.endsIn
    if adjusting and (v.lost or v.media ~= old.media or v.offset == adjusting.value or now() > adjusting.untilTime) then adjusting = nil end
    local people, me = {}, nil
    for _, p in ipairs(v.people) do
        p.name = B.fit(p.name, 18)
        people[p.id] = p
        if p.id == v.me then me = p else M.people[#M.people+1] = p end
    end
    M.people[#M.people+1] = me
    M.host, M.me = people[v.host], me
    local away = {}
    for _, id in ipairs(v.returning or {}) do
        if people[id] then
            people[id].late = true
            away[#away+1] = people[id].name
        end
    end
    M.returning = #away > 0 and join(away) or nil
    for _, id in ipairs(v.waiting) do
        if people[id] then
            people[id].late = true
            if id ~= v.me then M.waited[#M.waited+1] = people[id].name end
        end
    end
    settle()

    local events, fresh = {}, true
    if old then events, fresh = changes(old, known, people) end
    if old and old.queue and v.queue and #v.queue > #old.queue and v.queue[#v.queue].by == v.me then
        events[#events+1] = {key='queue', text=t('list.added', {label=M.queue[#M.queue].label})}
    end
    known = people
    if fresh and v.last and v.last.kind == 'media' and v.last.by ~= v.me then moved = now() end
    if v.phase ~= 'waiting' then waiting_since, forced = nil, nil
    elseif not waiting_since or fresh then waiting_since = now() end
    local starts = (v.startsIn or 0)/1000
    if starts > 1.2 then count_at = now()+starts
    -- A later view of the same start keeps the count.
    elseif not (count_at and math.abs(count_at-now()-starts) < 0.4) then count_at = nil end

    local own = fresh and old and v.last and v.last.by == v.me and v.last.kind
    if v.phase == 'paused' and (not old or old.phase ~= 'paused') then S.wake() end
    if own == 'pause' then speech.tell(t('time.paused', {time=speech.time(S.position, S.duration)}))
    elseif own == 'play' and v.phase ~= 'waiting' then speech.tell(t('time.playing')) end
    -- Only a new jump offers the prompt. After it fades the action is still in the room panel.
    if S.undo and S.undo.action and (not v.can or v.lost or v.undo ~= S.undo.action or v.media ~= S.undo.media) then
        S.undo = nil
    end
    if old and v.can and not v.lost and v.undo and old.undo ~= v.undo and v.media == cfg.room then
        S.undo = {action=v.undo, media=v.media, till=now()+8}
    elseif fresh and v.last and v.last.kind == 'seek' and not own then S.undo = nil end
    if old and old.lost and not v.lost and M.cut then table.insert(events, 1, {key='action', text=t('room.returned')}) end
    M.cut = v.lost and (M.cut or now()) or nil
    tell(events)
    for _, k in ipairs(v.knocks) do
        k.name = B.fit(k.name, 18)
        if not knocked[k.id] then speech.tell(t('room.knock', {name=k.name})) end
        knocked[k.id] = true
    end
    local changed = first ~= (M.queue[1] and M.queue[1].target.entry)
    if S.panel == 'list' and old and v.revision ~= old.revision then S.follow = nil end
    local retimed = old and (v.rate ~= old.rate or v.offset ~= old.offset or (fresh and v.last and v.last.kind == 'seek'))
    if changed or retimed or not old or v.lead ~= old.lead or v.phase ~= old.phase or v.lost ~= old.lost
        or v.media ~= old.media then
        require('episode').arm(changed or retimed)
    end
    if S.panel == 'room' or S.panel == 'list' then S.rows = nil end
    S.dirty = true
end

local REASON = {ended='ended', expired='ended', kicked='kicked', left='left', replaced='replaced'}
local parting = {}
-- What has to be undone when the room is over and the player goes on alone.
function M.finally(fn) parting[#parting+1] = fn end
local function over(m)
    if not M.on then return end
    local starting = M.phase() == 'waiting' or M.phase() == 'playing'
    if S.panel == 'room' or S.panel == 'list' then require('panels').close() end
    if S.undo and S.undo.action then S.undo = nil end
    if S.card and S.card.done then S.card.till, S.card.held = nil, true end
    M.queue, M.returning, M.ends_at, adjusting = {}, nil, nil, nil
    M.on, cfg.room = false, nil
    for _, fn in ipairs(parting) do fn() end
    view, picked, asked, waiting_since, count_at = nil, nil, nil, nil, nil
    M.view, M.cut, M.host, M.me = nil, nil, nil, nil
    M.people, M.waited, M.messages, M.unread = {}, {}, {}, 0
    floats.clear()
    -- Go back to the person's own speed. Rust may have left a correction halfway.
    S.speed, S.own_speed = S.own_speed, nil
    mp.set_property_number('speed', S.speed)
    if starting and not S.card and S.pause then mp.set_property_bool('pause', false) end
    local key = 'room.over.'..(REASON[m.reason] or 'lost')
    S.say(t(key), 6)
    S.wake()
end
local HANDLERS = {
    view=receive,
    said=function(m)
        if m.react then
            -- Their own is already there since they pressed it.
            if m.mine or not E.has(m.react) then return end
            reacted(m.react, m.from or m.name, m.name, m.color, math.max(1, math.min(TIMES, math.floor(tonumber(m.times) or 1))))
        elseif m.text then
            remember({name=B.fit(m.name, 18), from=m.from or m.name, color=m.color, photo=m.photo, text=m.text, mine=m.mine, old=m.old,
                at=m.old and -math.huge or now(), stamp=math.floor((tonumber(m.at) or os.time()*1000)/1000)})
            if m.mine or m.old then return end
            M.unread = M.unread+1
            speech.tell(m.name..': '..m.text)
        end
    end,
    open=function(m)
        S.open = {id=m.id}
        -- Nothing would be saved before the file is ready. `file-loaded` finishes the job.
        if S.ready then S.quit() end
    end,
    -- The others went on to an episode that isn't here. The window explains it.
    close=function()
        S.leaving = true
        if S.ready then S.quit() end
    end,
    photo=function(m)
        if type(m.id) == 'string' and type(m.file) == 'string' then people.photo(m.id, m.file); S.dirty = true end
    end,
    over=over,
    refused=function(m)
        if m.re == 'available' then return end -- A new queue will get a fresh report.
        if m.re == 'media' or m.re == 'advance' then picked = nil end
        if m.re == 'rate' or m.code == 'lost' then asked = nil; settle() end
        if m.code == 'queue-full' then say(t('room.queueFull'), 3)
        elseif m.code == 'stale' and m.re ~= 'media' then say(t('room.stale'), 3)
        elseif m.code == 'forbidden' then say(t('room.hostControls', {name=host()}), 2.5)
        elseif m.code == 'checking' then say(t('room.hostStarts', {name=host()}), 3)
        elseif m.code == 'slow-down' then say(t('room.slow'), 2)
        elseif m.code == 'lost' then say(t('room.offline'), 2.5) end
        S.dirty = true
    end,
}
if M.on then
    S.own_speed = cfg.speed or 1
    mp.register_script_message('room', function(text)
        local message = B.util.parse_json(text)
        local handle = type(message) == 'table' and M.on and HANDLERS[message.type]
        if handle then handle(message) end
    end)
    -- Whatever Rust said before this script was listening is lost, so ask for it.
    send({type='hello'})
end
return M
