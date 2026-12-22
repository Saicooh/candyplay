-- Introducción y créditos de este archivo. Otra versión del mismo episodio conserva los suyos.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local W = require 'widgets'
local A = require 'actions'
local marks = require 'marks'
local G = T.G
local SOURCE = {own='Marca tuya', chapter='Según los capítulos', sound='Según el sonido'}
local START = {intro='La introducción empieza aquí', ending='Los créditos empiezan aquí'}
local FINISH = {intro='La introducción termina aquí', ending='Los créditos terminan aquí'}

local function section(rows, kind)
    local id, s = kind.id, marks.of(kind.id)
    local function add(row) rows[#rows+1] = row end
    add(W.section(kind.name, id == 'intro' and G.play or G.cut, s and SOURCE[s.source]))
    if s then
        for _, e in ipairs({{'from', 'Empieza'}, {'to', 'Termina'}}) do
            local edge = e[1]
            add(W.stepper('panel:'..id..edge, e[2], B.clock(s[edge]), function(d) marks.set(id, edge, s[edge]+d) end,
                {w=62, text='Aquí', name=kind.name..', '..e[2]:lower()..' en este momento', fn=function() marks.set(id, edge, S.position) end}))
        end
        add(W.row('panel:try'..id, 'Probar el salto', function() A.seek_to(s.from) end, {icon=G.play}))
        add(W.row('panel:clear'..id, 'Quitar', function() marks.clear(id) end, {icon=G.close}))
    else
        add(W.row('panel:start'..id, START[id], function() marks.set(id, 'from', S.position) end,
            {icon=G.cut, h=50, note='Después puedes ajustar el final'}))
        add(W.row('panel:end'..id, FINISH[id], function() marks.set(id, 'to', S.position) end,
            {icon=G.cut, h=50, note='Se cuenta minuto y medio hacia atrás'}))
    end
    local other = marks.fallback(id)
    if other then
        add(W.row('panel:reset'..id, other.source == 'chapter' and 'Usar los capítulos' or 'Usar lo que indica el sonido',
            function() marks.reset(id) end, {icon=G.undo}))
    end
end
return function(M)
    local rows = {}
    for i, kind in ipairs(marks.KINDS) do
        if not kind.chapters then
            if i > 1 then rows[#rows+1] = W.divider end
            section(rows, kind)
        end
    end
    M.list(360, rows)
end
