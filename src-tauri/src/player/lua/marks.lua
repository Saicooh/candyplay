-- Apertura de este archivo: la que fijó el usuario o la que indican los capítulos.
local B = require 'base'
local S = require 'state'
local M = {}
local LENGTH = 90 -- Lo que dura casi cualquier apertura, hasta que se ajusta el final

local chapters, index = {}, -1
mp.observe_property('chapter-list', 'native', function(_, v) chapters = v or {}; S.dirty = true end)
mp.observe_property('chapter', 'number', function(_, v) index = v or -1; S.dirty = true end)
local function opening(c)
    local title = (c and c.title or ''):lower()
    return title:find('opening') or title:find('intro') or title:match('^op%d*%s*$')
end
-- La apertura según los capítulos del archivo
local function chapter(at)
    for i, c in ipairs(chapters) do
        if (not at or i == at) and opening(c) and chapters[i+1] then return {from=c.time, to=chapters[i+1].time} end
    end
end
function M.range()
    local own = S.intro
    if own then return not own.off and own or nil, true end
    return chapter(), false
end
-- Punto al que se puede saltar ahora mismo
function M.target()
    if not B.cfg.skipIntro then return end
    local own = S.intro
    if own then
        if not own.off and S.position >= own.from and S.position < own.to-0.5 then return own.to end
        return
    end
    local c = chapter(index+1)
    return c and c.to
end
function M.skip()
    local to = M.target()
    if not to then return false end
    S.undo = {pos=S.position, till=B.now()+8}
    mp.commandv('seek', to, 'absolute+exact')
    S.wake()
    S.say('Introducción saltada')
    return true
end
function M.undo()
    if not S.undo then return false end
    mp.commandv('seek', S.undo.pos, 'absolute+exact')
    -- Tras deshacer no se ofrece otra vez hasta salir de la apertura
    S.undo = nil
    S.wake()
    return true
end
local function store(range)
    S.intro = range
    S.new_intro = range or false
    S.save()
    S.dirty = true
end
function M.set(edge, at)
    local r = M.range() or {}
    r = {from=r.from, to=r.to}
    r[edge] = math.max(0, math.min(at, S.duration > 0 and S.duration or at))
    if edge == 'from' and (not r.to or r.to <= r.from) then
        r.to = math.min(r.from+LENGTH, S.duration > 0 and S.duration or r.from+LENGTH)
    elseif edge == 'to' and (not r.from or r.from >= r.to) then
        r.from = math.max(0, r.to-LENGTH)
    end
    store(r)
end
-- Sin capítulos no hay nada que ocultar, así que basta con olvidar la marca
function M.clear() store(chapter() and {off=true} or nil) end
function M.reset() store(nil) end
function M.has_chapter() return chapter() ~= nil end
return M
