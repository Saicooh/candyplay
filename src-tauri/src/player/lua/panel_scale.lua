-- Panel del escalado. Lo que se elige se ve enseguida, también en pausa.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local G = T.G
local A = require 'actions'
local scaler = require 'scaler'
local tune = require 'tune'
local t = B.t
local NOTES = {off=t('scale.notes.normal'), lines=t('scale.notes.crisp'), sharp=t('scale.notes.sharp'), fsr=t('scale.notes.fsr'),
    nis=t('scale.notes.nis'), sgsr=t('scale.notes.sgsr'), anime4k=t('scale.notes.anime4k')}

local function status()
    local name = scaler.NAMES[scaler.wanted]
    if scaler.preparing() then return t('scale.preparing', {name=name}) end
    if scaler.problem then return scaler.problem..'.' end
    if not scaler.useful() then return t('scale.useless') end
    if scaler.active() == 'off' then return t('scale.byMpv') end
    local ms = scaler.cost()
    if ms < 0.05 then return t('scale.applying', {name=name}) end
    return t('scale.cost', {used=B.decimal('%.1f', ms), total=B.decimal('%.1f', scaler.budget())})
end
return function(P)
    local w, h, a, b = scaler.sizes()
    local rows = {W.fact(t('scale.video'), w..' × '..h), W.fact(t('scale.screen'), math.floor(a)..' × '..math.floor(b)),
        {h=34, draw=function(x, y) D.label(x+24, y+14, B.cut(status(), 56), 14, T.C.dim, 4, T.TEXT) end}, W.divider}
    for _, mode in ipairs(scaler.ORDER) do
        rows[#rows+1] = W.row('panel:scale-'..mode, scaler.NAMES[mode], function() scaler.set(mode) end,
            {h=50, on=scaler.wanted == mode, note=NOTES[mode]})
        if scaler.tuned() == mode and #tune.list(mode) > 0 then
            rows[#rows+1] = W.row('panel:tune', t('scale.options', {name=scaler.NAMES[mode]}), P.submenu('tune'), {h=42, icon=G.sliders, arrow=true})
        end
    end
    P.list(352, rows, function(x, y, wide)
        W.checkbox('panel:remember', x+18, y, wide-40, t('actions.remember'), S.remember, A.toggle_remember)
    end)
end
