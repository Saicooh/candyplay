-- Panel del escalado. Lo que se elige se ve enseguida, también en pausa.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local A = require 'actions'
local models = require 'models'
local scaler = require 'scaler'
local NOTES = {off='Sin retocar las líneas', lines='Reconstruye las líneas finas', sharp='Líneas más marcadas y menos ruido'}

local function comma(v) return (string.format('%.1f', v):gsub('%.', ',')) end
local function status()
    if models.preparing(scaler.wanted) then return 'Preparando el modelo por primera vez…' end
    if scaler.problem then return scaler.problem..'.' end
    if not scaler.useful() then return 'Este vídeo casi no se amplía, así que no cambiará.' end
    if scaler.active() == 'off' then return 'Se amplía con el escalador de mpv.' end
    local ms = models.cost()
    if ms < 0.05 then return 'El modelo se está aplicando.' end
    return 'La tarjeta gráfica usa '..comma(ms)..' de '..comma(scaler.budget())..' ms por imagen.'
end
return function(P)
    local w, h, a, b = scaler.sizes()
    local rows = {W.fact('Vídeo', w..' × '..h), W.fact('En pantalla', math.floor(a)..' × '..math.floor(b)), W.divider}
    for _, mode in ipairs(scaler.ORDER) do
        rows[#rows+1] = W.row('panel:scale-'..mode, scaler.NAMES[mode], function() scaler.set(mode) end,
            {h=50, on=scaler.wanted == mode, note=NOTES[mode]})
    end
    rows[#rows+1] = {h=36, draw=function(x, y) D.label(x+24, y+18, B.cut(status(), 56), 14, T.C.dim, 4, T.TEXT) end}
    P.list(352, rows, function(x, y, wide)
        W.checkbox('panel:remember', x+18, y, wide-40, 'Recordar para esta serie', S.remember, A.toggle_remember)
    end)
end
