-- Use manual marks first, then chapters, then audio matches.
local B = require 'base'
local S = require 'state'
local room = require 'room'
local M = {}
local t = B.t
local LENGTH = 90 -- Default span in seconds until the other boundary is set
local END = 3     -- Seconds from EOF within which a skip ends playback

M.KINDS = {
    {id='intro', name=t('marks.intro.name'), skip=t('marks.intro.skip'), done=t('marks.intro.skipped'), width=160,
        words={'opening', 'intro'}, short='^op%d*%s*$'},
    {id='ending', name=t('marks.ending.name'), skip=t('marks.ending.skip'), done=t('marks.ending.skipped'), width=132,
        words={'ending', 'credit', 'crédit', 'cierre'}, short='^ed%d*%s*$'},
    {id='preview', skip=t('marks.preview.skip'), done=t('marks.preview.skipped'), width=122, chapters=true,
        words={'preview', 'avance', 'next episode', 'próximo episodio'}, short='^pv%d*%s*$'},
    {id='recap', skip=t('marks.recap.skip'), done=t('marks.recap.skipped'), width=158, chapters=true,
        words={'recap','resumen','anteriormente','previously'}},
}
-- Short tags such as OP2 match whole titles. User terms are always literal.
for _, kind in ipairs(M.KINDS) do
    local configured = B.cfg[kind.id..'Words']
    if type(configured) == 'string' then
        kind.words, kind.tags, kind.short = {}, {}, nil
        for word in configured:gmatch('[^,]+') do
            word = word:lower():match('^%s*(.-)%s*$')
            if word == 'op' or word == 'ed' or word == 'pv' then
                kind.tags[word] = true
            elseif word ~= '' then
                kind.words[#kind.words+1] = word
            end
        end
    end
end
local found = B.session.found or {}
local chapters, known, length = {}, nil, nil
local function refresh() known = nil; S.dirty = true end
mp.observe_property('chapter-list', 'native', function(_, v) chapters = v or {}; refresh() end)

-- A post-credits scene is story even when the title contains a configured
-- credit keyword. Keep explicit manual marks independent of these heuristics.
local function story(title)
    local tight = title:lower():gsub('É','e'):gsub('é','e'):gsub('Í','i'):gsub('í','i'):gsub('–',''):gsub('—',''):gsub('[%s%p]+','')
    return B.has(tight, {'postcredit','poscredit','midcredit','aftercredit','afterthecredit',
        'despuesdeloscredit','trasloscredit','entrecredit','escenacredit','creditsscene',
        'duringcredit','afterending','aftered','postedscene','postending'})
end
local function matches(title, words)
    for _, word in ipairs(words) do
        if word == 'ending' then
            if title:match('^%s*ending%f[%A]') or title:match('%f[%a]ending%s*%d*%s*$') then return true end
        elseif title:find(word,1,true) then return true end
    end
end
-- Keep credit blocks separate to preserve scenes between them.
local function from_chapters(kind)
    local list = {}
    for i, c in ipairs(chapters) do
        local title = (c.title or ''):lower()
        local to = chapters[i+1] and chapters[i+1].time or S.duration
        local short = kind.tags and kind.tags[title:match('^%s*(%a+)%s*%d*%s*$')] or (kind.short and title:match(kind.short))
        if (matches(title, kind.words) or short) and to > c.time and not story(title) then
            list[#list+1] = {kind=kind, from=c.time, to=to, source='chapter'}
        end
    end
    return list
end
local function from_sound(kind)
    local s = found[kind.id]
    if not s then return {} end
    local to = s.to
    for i,c in ipairs(chapters) do
        if c.time < to and story(c.title or '') and (not chapters[i+1] or chapters[i+1].time > s.from) then
            to = c.time
        end
    end
    return to > s.from and {{kind=kind, from=s.from, to=to, source='sound'}} or {}
end
local function automatic(kind)
    local list = from_chapters(kind)
    return #list > 0 and list or from_sound(kind)
end
function M.all()
    if known and length == S.duration then return known end
    known, length = {}, S.duration
    for _, kind in ipairs(M.KINDS) do
        local own = S.marks[kind.id]
        local list = own and (own.off and {} or {{kind=kind, from=own.from, to=own.to, source='own'}}) or automatic(kind)
        for _, s in ipairs(list) do known[#known+1] = s end
    end
    return known
end
function M.target()
    if not B.cfg.skipIntro then return end
    for _, s in ipairs(M.all()) do
        if S.position >= s.from and S.position < s.to-0.5 then return s end
    end
end
-- Keep each block available on rewind or undo, even after a chapter refresh.
local skipped = {intro={}, ending={}}
local function skip(s, position, at_end)
    local seen = skipped[s.kind.id]
    if seen then seen[s.from] = true end
    if at_end then
        mp.commandv('seek', S.duration-0.2, 'absolute+exact')
        if not room.on then mp.set_property_bool('pause', false) end
        return true
    end
    -- Shared undo comes from the room once the jump is accepted. Older servers
    -- can only undo the skip on the player that requested it.
    if not (room.view and room.view.queue) then S.undo = {pos=position, till=B.now()+8} end
    mp.commandv('seek', s.to, 'absolute+exact')
    S.wake()
    S.say(s.kind.done, 2.5)
    return true
end
function M.skip()
    local s = M.target()
    if not s then return false end
    if room.blocked() then return true end
    return skip(s, S.position, S.duration > 0 and s.to > S.duration-END)
end
local enabled = {intro=B.cfg.autoSkipIntro, ending=B.cfg.autoSkipEnding}
if B.cfg.skipIntro and not room.on and (enabled.intro or enabled.ending) then
    mp.observe_property('time-pos', 'number', function(_, pos)
        if not pos or not S.ready or not S.live or S.duration <= 0 or S.pause or S.seeking
            or S.ended or S.card or S.panel == 'marks' or S.compare then return end
        for _, s in ipairs(M.all()) do
            local id = s.kind.id
            if enabled[id] and not skipped[id][s.from] and pos >= s.from and pos < s.to-0.5 then
                -- Preserve even a short post-credits scene.
                return skip(s, pos, s.to >= S.duration)
            end
        end
    end)
end
function M.undo()
    if not S.undo then return false end
    if room.blocked() then return true end
    if S.undo.action then
        room.undo(S.undo.action, S.undo.media)
        return true
    end
    mp.commandv('seek', S.undo.pos, 'absolute+exact')
    S.undo = nil
    S.wake()
    return true
end

function M.of(id)
    local first
    for _, s in ipairs(M.all()) do
        if s.kind.id == id then
            if S.position >= s.from and S.position < s.to then return s end
            first = first or s
        end
    end
    return first
end
local function store(id, range)
    S.marks[id] = range
    S.new_marks = S.new_marks or {}
    S.new_marks[id] = range or false
    refresh()
    S.save()
end
function M.set(id, edge, at)
    local s = M.of(id) or {}
    local r = {from=s.from, to=s.to}
    local last = S.duration > 0 and S.duration or math.huge
    r[edge] = math.max(0, math.min(at, last))
    if edge == 'from' and (not r.to or r.to <= r.from) then r.to = math.min(r.from+LENGTH, last)
    elseif edge == 'to' and (not r.from or r.from >= r.to) then r.from = math.max(0, r.to-LENGTH) end
    store(id, r)
end
local function kind_of(id)
    for _, k in ipairs(M.KINDS) do if k.id == id then return k end end
end
function M.fallback(id) return S.marks[id] and automatic(kind_of(id))[1] end
-- An explicit off flag suppresses an automatic mark. Removing the override restores it.
function M.clear(id) store(id, #automatic(kind_of(id)) > 0 and {off=true} or nil) end
function M.reset(id) store(id, nil) end
return M
