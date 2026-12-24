-- Buscar una frase entre las que ya se han oído.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local dialogue = require 'dialogue'
local G = T.G
local M = {}
local query, built = '', nil
local shown

local function update(text)
    query, shown = text, nil
    S.rows, S.scroll, S.focus = nil, 0, nil
    S.wake()
end
function M.type(text) update(query..text) end
local function erase()
    update((query:gsub('[%z\1-\127\194-\244][\128-\191]*$', '')))
end
-- Las teclas solo escriben mientras el panel está abierto
function M.start()
    query, built, shown = '', nil, nil
    dialogue.load()
    mp.add_forced_key_binding('any_unicode', 'candy-type', function(e)
        if (e.event == 'down' or e.event == 'repeat' or e.event == 'press') and e.key_text then M.type(e.key_text) end
    end, {repeatable=true, complex=true})
    mp.add_forced_key_binding('BS', 'candy-erase', erase, {repeatable=true})
end
function M.stop()
    mp.remove_key_binding('candy-type')
    mp.remove_key_binding('candy-erase')
end
-- Intro sin selección reproduce la primera coincidencia visible.
function M.first()
    local row = S.rows and S.rows[S.scroll+1]
    if row and row.id then row.fn() end
end
-- La parte de una frase larga en la que está lo buscado
local function excerpt(l)
    local at = query ~= '' and l.plain and l.plain:find(dialogue.plain(query), 1, true)
    if not at or at <= 38 then return l.text end
    local start = l.text:find(' ', at-26, true)
    return start and '…'..l.text:sub(start) or l.text
end
local function build(panels)
    local rows = {}
    local list, n
    if query == '' then list, n = dialogue.lines() else list, n = dialogue.find(query) end
    local current
    for i = 1, n do
        local l = list[i]
        local at = dialogue.at(l)
        if at <= S.position then current = i end
        rows[i] = W.row('panel:l'..i, excerpt(l), function() panels.close(); dialogue.go(l) end, {h=50, note=B.clock(at)})
    end
    if #rows == 0 then
        local problem = dialogue.problem()
        if problem then
            rows[1] = W.row('panel:choose-sub', 'Elegir subtítulos', function() panels.open('tracks') end,
                {h=50, icon=G.cc, note=problem, arrow=true})
        else
            rows[1] = W.fact(dialogue.loading() and 'Leyendo los subtítulos…'
                or query == '' and 'Aún no se ha dicho nada' or 'Sin coincidencias hasta ahora', '')
        end
    elseif query == '' then S.scroll = math.max(0, (current or #rows)-4) end
    return rows
end
-- Muestra el final de una consulta larga sin cortar un carácter UTF-8 por la mitad.
local function tail(text)
    local chars, units = {}, 0
    for c in text:gmatch('[%z\1-\127\194-\244][\128-\191]*') do chars[#chars+1] = c end
    for i = #chars, 1, -1 do
        units = units + (#chars[i] >= 3 and 2 or 1)
        if units > 30 then return '…'..table.concat(chars, '', i+1) end
    end
    return text
end
local field = {h=48, draw=function(x, y, a)
    local C = T.C
    D.rounded(x+24, y, a-48, 36, 8, C.soft, 0, C.edge)
    D.glyph(x+36, y+19, G.search, 14, C.dim, 4)
    local empty = query == ''
    shown = shown or (empty and 'Escribe parte de la frase' or tail(query)..'▏')
    D.label(x+62, y+17, shown, 16, empty and C.dim or C.fg, 4, T.TEXT)
    if not empty then
        W.button('panel:clear', x+a-59, y+2, 32, 32, '', function() update('') end,
            {icon=G.close, size=10, name='Borrar búsqueda'})
    end
end}
function M.draw(panels)
    local _, count = dialogue.lines()
    if not S.rows or (built ~= count and not S.focus) then
        S.rows, built = build(panels), count
    end
    panels.list(420, S.rows, nil, field)
end
return M
