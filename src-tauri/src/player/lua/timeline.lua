-- Línea de tiempo: lo visto, lo que ya está leído, los tramos que se pueden saltar y la miniatura.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local A = require 'actions'
local marks = require 'marks'
local thumbs = require 'thumbs'
local M = {}

-- Lo que ya se ha leído solo importa cuando el archivo viene de otro equipo
local ranges = {}
if B.session.remote then
    mp.observe_property('demuxer-cache-state', 'native', function(_, v)
        ranges = v and v['seekable-ranges'] or {}
        S.dirty = true
    end)
end
local seeking
mp.observe_property('paused-for-cache', 'bool', function(_, on) S.starved = on; S.dirty = true end)
mp.observe_property('seeking', 'bool', function(_, on) seeking = on and B.now() or nil; S.dirty = true end)
-- El vídeo espera datos. Un salto corto no llega a mostrarlo.
function M.waiting()
    return S.ready and not S.card and (S.starved or (seeking and B.now()-seeking > 0.6)) or false
end
function M.pending() return seeking ~= nil end

function M.draw(x0, x1, line)
    local C = T.C
    local width = x1-x0
    local pos = S.drag and S.drag.id == 'bar:time' and S.drag.value and S.drag.value*S.duration or S.position
    local ratio = S.duration > 0 and math.min(1, pos/S.duration) or 0
    D.rounded(x0, line-2, width, 4, 2, C.rail, C.bar and 40 or 70)
    if S.duration > 0 then
        for _, r in ipairs(ranges) do
            local a, b = math.max(0, r.start/S.duration), math.min(1, r['end']/S.duration)
            if b-a > 0.002 then D.rounded(x0+width*a, line-2, width*(b-a), 4, 2, C.fg, C.bar and 120 or 60) end
        end
    end
    D.rounded(x0, line-2, math.max(4, width*ratio), 4, 2, C.accent)
    if S.duration > 0 then
        for _, s in ipairs(marks.all()) do
            for _, at in ipairs({s.from, s.to}) do
                D.rounded(x0+width*math.min(1, at/S.duration)-1, line-5, 2, 10, 1, C.fg, 40)
            end
        end
    end
    local hover, focused = false, false
    if S.duration > 0 then
        hover, focused = W.hit('bar:time', x0-6, line-12, width+12, 24, function() end, B.t('bar.time', {time=B.clock(pos)}),
            {x=x0, w=width, set=function(v, done) if done then A.seek_to(v*S.duration) end end})
    end
    local knob = (hover or focused) and 8 or 5.5
    D.rounded(x0+width*ratio-knob, line-knob, knob*2, knob*2, knob, C.knob)
    if focused then W.ring(x0-4, line-9, width+8, 18, 8) end
    if hover or (S.drag and S.drag.id == 'bar:time') then
        local px = math.max(x0, math.min(x1, W.mx))
        local at = (px-x0)/width*S.duration
        local high, left, wide = thumbs.show(at, px, line-46)
        if high then
            D.rounded(left-3, line-46-high-3, wide+6, high+6, 6, C.panel, 255, C.edge, 3)
            px = left+wide/2
        end
        D.rounded(px-32, line-40, 64, 25, 6, C.panel, 0, C.edge)
        D.label(px, line-27, B.clock(at), 15)
        return pos, true
    end
    return pos, false
end
return M
