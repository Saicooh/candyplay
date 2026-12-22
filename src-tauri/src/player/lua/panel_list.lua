-- Lista lateral: la cola y los episodios de la temporada.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local W = require 'widgets'
local episode = require 'episode'
local G, cfg = T.G, B.cfg

local function queue(rows)
    rows[1] = W.section('En cola', G.queue)
    for i, item in ipairs(S.queue) do
        local buttons = {}
        if i > 1 then buttons[1] = {icon=G.up, name='Subir en la cola', fn=function() episode.move(i, -1) end} end
        if i < #S.queue then buttons[#buttons+1] = {icon=G.down, name='Bajar en la cola', fn=function() episode.move(i, 1) end} end
        buttons[#buttons+1] = {icon=G.close, name='Quitar de la cola', size=10, fn=function() episode.unqueue(i) end}
        rows[#rows+1] = W.row('panel:q'..i, item.label, function()
            table.remove(S.queue, i)
            episode.open({id=item.id, path=item.path})
        end, {h=50, note=item.title ~= '' and item.title or 'Archivo', buttons=buttons, within='panel:q'..i..':'})
    end
    rows[#rows+1] = W.divider
end
local function build(close)
    local rows, current = {}, nil
    if #S.queue > 0 then queue(rows) end
    if #(cfg.episodes or {}) > 0 then rows[#rows+1] = W.section(B.cut(B.session.title, 34), G.list) end
    for _, e in ipairs(cfg.episodes or {}) do
        local id = 'panel:e'..e.id
        if e.now then current = #rows+1 end
        local state = e.now and 'Reproduciendo' or e.missing and 'Sin archivo' or e.note
        rows[#rows+1] = W.row(id, e.label, function()
            if e.now then return close() end
            if e.missing then return S.say('Este episodio no está disponible ahora mismo') end
            episode.open({id=e.id})
        end, {h=50, on=e.now, note=state, within=id..':', buttons=not e.now and not e.missing and {{icon=G.add, name='Añadir a la cola', fn=function()
            episode.enqueue({id=e.id, label=e.label, title=B.session.title})
            S.say(e.label..' en la cola')
        end}} or nil})
    end
    if #rows == 0 then rows[1] = W.fact('No hay más episodios en esta temporada', '') end
    return rows, current
end
return function(M)
    if not S.rows then
        local first = S.scroll == 0
        local current
        S.rows, current = build(M.close)
        -- Al abrirla se ve el episodio actual con el anterior encima
        if first and current and #S.queue == 0 then S.scroll = math.max(0, current-3) end
    end
    M.list(380, S.rows)
end
