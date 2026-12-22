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

function M.type(text)
    query = query..text
    S.rows, S.scroll, S.focus = nil, 0, nil
    S.wake()
end
local function erase()
    query = query:gsub('[%z\1-\127\194-\244][\128-\191]*$', '')
    S.rows, S.scroll, S.focus = nil, 0, nil
    S.wake()
end
-- Las teclas solo escriben mientras el panel está abierto
function M.start()
    query, built = '', nil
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
-- Intro sin haber elegido una fila abre la primera
function M.first()
    for _, r in ipairs(S.rows or {}) do if r.id then return r.fn() end end
end
-- La parte de una frase larga en la que está lo buscado
local function excerpt(l)
    local at = query ~= '' and l.plain and l.plain:find(dialogue.plain(query), 1, true)
    if not at or at <= 38 then return l.text end
    local start = l.text:find(' ', at-26, true)
    return start and '…'..l.text:sub(start) or l.text
end
local function build(close)
    local rows = {}
    local list, n
    if query == '' then list, n = dialogue.lines() else list, n = dialogue.find(query) end
    local current
    for i = 1, n do
        local l = list[i]
        local at = dialogue.at(l)
        if at <= S.position then current = i end
        rows[i] = W.row('panel:l'..i, excerpt(l), function() close(); dialogue.go(l) end, {h=50, note=B.clock(at)})
    end
    if #rows == 0 then
        rows[1] = W.fact(dialogue.problem() or dialogue.loading() and 'Leyendo los subtítulos…'
            or query == '' and 'Aún no se ha dicho nada' or 'Ninguna frase dicha hasta ahora coincide', '')
    elseif query == '' then S.scroll = math.max(0, (current or #rows)-4) end
    return rows
end
local field = {h=48, draw=function(x, y, a)
    local C = T.C
    D.rounded(x+24, y, a-48, 36, 8, C.soft, 0, C.edge)
    D.glyph(x+36, y+19, G.search, 14, C.dim, 4)
    local empty = query == ''
    D.label(x+62, y+17, empty and 'Escribe parte de la frase' or query..'▏', 16, empty and C.dim or C.fg, 4, T.TEXT)
end}
function M.draw(panels)
    -- Mientras no se busca nada, las frases nuevas se añaden al final
    local _, count = dialogue.lines()
    if not S.rows or (query == '' and built ~= count and not S.focus) then
        S.rows, built = build(panels.close), count
    end
    panels.list(420, S.rows, nil, field)
end
return M
