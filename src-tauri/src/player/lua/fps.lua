-- Fotogramas por segundo: los del vídeo y, con Lossless Scaling, los que llegan a la pantalla.
-- La interpolación de mpv solo mezcla los que ya hay, así que con ella no hay segundo número.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local speech = require 'speech'
local lossless = require 'lossless'
local M = {}
local before

local function source()
    local fps, measured = mp.get_property_number('container-fps', 0), mp.get_property_number('estimated-vf-fps', 0)
    -- Algunos archivos no dicen su frecuencia y en otros cambia a mitad del vídeo
    if measured > 0 and math.abs(measured-fps) > 0.05*fps then fps = measured end
    return fps*S.speed
end
function M.measure()
    if not S.fps then return end
    M.base = M.base or source()
    -- En pausa se queda lo último que se midió
    if mp.get_property_bool('core-idle', false) then before = nil; return end
    local stats = lossless.on() and mp.get_property_native('lsfg-stats')
    local a, b = before, {at=B.now(), images=stats and stats.unique_generated+stats.unique_original,
        lost=mp.get_property_number('frame-drop-count', 0)+mp.get_property_number('decoder-frame-drop-count', 0)}
    before = b
    local seconds = a and b.at-a.at
    M.base = math.max(0, source()-(a and math.max(0, b.lost-a.lost)/seconds or 0))
    if not b.images then M.shown = nil
    -- mpv empieza a contar de nuevo tras un salto
    elseif a and a.images and b.images >= a.images then M.shown = (b.images-a.images)/seconds end
    S.dirty = true
end
function M.toggle()
    S.fps, before = not S.fps, nil
    M.measure()
    S.save()
    S.dirty = true
    speech.tell(B.t(S.fps and 'states.on' or 'states.off', {name=B.t('more.fps')}))
end
function M.text()
    if not M.base or M.base <= 0 then return end
    local text = string.format('%.0f', M.base)
    return lossless.on() and M.shown and text..string.format(' / %.0f', M.shown) or text
end
function M.draw(x, y)
    local text = M.text()
    if not text then return end
    T.with(T.over, function()
        D.rounded(x, y, #text*5.4+48, 28, 7, T.C.panel, 50)
        D.pair(x+11, y+13, text, 17, '  '..B.t('more.fpsUnit'), 14, 'FFFFFF', 'C4C4CE')
    end)
end
mp.register_event('seek', function() before = nil end)
mp.add_periodic_timer(1, M.measure)
return M
