-- Introducción, créditos y avance de este archivo. Manda lo que fijó el usuario, después los capítulos y
-- por último lo que se encontró por el sonido.
local B = require 'base'
local S = require 'state'
local M = {}
local LENGTH = 90 -- Lo que dura casi cualquier canción, hasta que se ajusta el otro extremo
local END = 3     -- Si después queda menos que esto, el episodio se da por terminado

M.KINDS = {
    {id='intro', name='Introducción', skip='Saltar introducción', done='Introducción saltada', width=160,
        words={'opening', 'intro'}, short='^op%d*%s*$'},
    {id='ending', name='Créditos', skip='Saltar créditos', done='Créditos saltados', width=132,
        words={'ending', 'credit', 'crédit', 'cierre'}, short='^ed%d*%s*$'},
    -- Solo se reconoce por los capítulos
    {id='preview', name='Avance', skip='Saltar avance', done='Avance saltado', width=122, chapters=true,
        words={'preview', 'avance', 'next episode', 'próximo episodio'}, short='^pv%d*%s*$'},
}
local found = B.session.found or {}
local chapters, known, length = {}, nil, nil
local function refresh() known = nil; S.dirty = true end
mp.observe_property('chapter-list', 'native', function(_, v) chapters = v or {}; refresh() end)

-- Cada bloque de créditos va por separado, así que lo que hay entre dos no se pierde
local function from_chapters(kind)
    local list = {}
    for i, c in ipairs(chapters) do
        local title = (c.title or ''):lower()
        local to = chapters[i+1] and chapters[i+1].time or S.duration
        if (B.has(title, kind.words) or title:match(kind.short)) and to > c.time then
            list[#list+1] = {kind=kind, from=c.time, to=to, source='chapter'}
        end
    end
    return list
end
local function from_sound(kind)
    local s = found[kind.id]
    return s and {{kind=kind, from=s.from, to=s.to, source='sound'}} or {}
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
-- Tramo en el que está el vídeo ahora mismo
function M.target()
    if not B.cfg.skipIntro then return end
    for _, s in ipairs(M.all()) do
        if S.position >= s.from and S.position < s.to-0.5 then return s end
    end
end
function M.skip()
    local s = M.target()
    if not s then return false end
    if S.duration > 0 and s.to > S.duration-END then
        -- Detrás no hay nada, así que se pasa al final del episodio
        mp.commandv('seek', S.duration-0.2, 'absolute+exact')
        mp.set_property_bool('pause', false)
        return true
    end
    S.undo = {pos=S.position, till=B.now()+8}
    mp.commandv('seek', s.to, 'absolute+exact')
    S.wake()
    S.say(s.kind.id == 'ending' and s.kind.done..'  ·  Queda una parte final' or s.kind.done, 2.5)
    return true
end
function M.undo()
    if not S.undo then return false end
    mp.commandv('seek', S.undo.pos, 'absolute+exact')
    -- Tras deshacer no se ofrece otra vez hasta salir del tramo
    S.undo = nil
    S.wake()
    return true
end

-- Edición -----------------------------------------------------------------------

-- El tramo de un tipo. Si hay varios, el que se está viendo.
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
-- Lo que se usaría sin la marca del usuario
function M.fallback(id) return S.marks[id] and automatic(kind_of(id))[1] end
-- Si no hay nada que ocultar basta con olvidar la marca
function M.clear(id) store(id, #automatic(kind_of(id)) > 0 and {off=true} or nil) end
function M.reset(id) store(id, nil) end
return M
