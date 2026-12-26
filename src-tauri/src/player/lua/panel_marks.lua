-- Introducción y créditos de este archivo. Otra versión del mismo episodio conserva los suyos.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local W = require 'widgets'
local A = require 'actions'
local marks = require 'marks'
local G = T.G
local t = B.t
local SOURCE = {own=t('marks.own'), chapter=t('marks.chapter'), sound=t('marks.sound')}
local START = {intro=t('marks.intro.startsHere'), ending=t('marks.ending.startsHere')}
local FINISH = {intro=t('marks.intro.endsHere'), ending=t('marks.ending.endsHere')}

local function section(rows, kind)
    local id, s = kind.id, marks.of(kind.id)
    local function add(row) rows[#rows+1] = row end
    add(W.section(kind.name, id == 'intro' and G.play or G.cut, s and SOURCE[s.source]))
    if s then
        for _, edge in ipairs({'from', 'to'}) do
            local first = edge == 'from'
            add(W.stepper('panel:'..id..edge, t(first and 'marks.starts' or 'marks.ends'), B.clock(s[edge]),
                function(d) marks.set(id, edge, s[edge]+d) end,
                {w=62, text=t('marks.here'), name=t(first and 'marks.startsNow' or 'marks.endsNow', {name=kind.name}),
                    fn=function() marks.set(id, edge, S.position) end}))
        end
        add(W.row('panel:try'..id, t('marks.try'), function() A.seek_to(s.from) end, {icon=G.play}))
        add(W.row('panel:clear'..id, t('marks.remove'), function() marks.clear(id) end, {icon=G.close}))
    else
        add(W.row('panel:start'..id, START[id], function() marks.set(id, 'from', S.position) end,
            {icon=G.cut, h=50, note=t('marks.endLater')}))
        add(W.row('panel:end'..id, FINISH[id], function() marks.set(id, 'to', S.position) end,
            {icon=G.cut, h=50, note=t('marks.startBefore')}))
    end
    local other = marks.fallback(id)
    if other then
        add(W.row('panel:reset'..id, t(other.source == 'chapter' and 'marks.useChapters' or 'marks.useSound'),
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
