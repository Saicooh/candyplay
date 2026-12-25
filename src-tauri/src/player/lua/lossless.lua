-- Imágenes intermedias de Lossless Scaling. Las genera el mpv de mpv-lossless con la DLL de este equipo.
-- Van encima de la interpolación de mpv, que sigue ahí para lo que no admiten.
local B = require 'base'
local S = require 'state'
local scaler = require 'scaler'
local tune = require 'tune'
local M = {available=B.session.lossless == true}
-- El segundo intento, si la tarjeta no llega con lo elegido, pide menos imágenes y analiza la mitad
local STEPS = 2
local wanted, step, broken = false, 1, false
local older -- El modelo elegido falló y se usa la versión anterior
local timer, before
local late = 0

function M.on() return M.available and mp.get_property_bool('lsfg-enable', false) end
-- El modelo que se está usando. Con una versión antigua de Lossless Scaling mpv cambia el 4 por el 3.1.
function M.model()
    local model = older or tune.values('lsfg').model
    local real = (mp.get_property_native('lsfg-stats') or {}).version
    if model == '4' and real == '3.1' then model = real end
    return tune.name('lsfg', 'model', model)
end
-- Hacen falta al menos tres refrescos por cada dos fotogramas para que quepan imágenes nuevas
local function fits()
    local hz = mp.get_property_number('display-fps', 0)
    -- Algunos archivos no dicen su frecuencia y mpv la mide tras las primeras imágenes
    local fps = mp.get_property_number('container-fps') or mp.get_property_number('estimated-vf-fps', 0)
    local gamma = mp.get_property('video-params/gamma')
    return fps > 0 and hz/fps/S.speed >= 1.5 and gamma ~= 'pq' and gamma ~= 'hlg'
end
-- Solo sirve lo medido durante una reproducción continua
local function restart() before, late = nil, 0 end
local function apply()
    if timer then timer:kill(); timer = nil end
    local _, height, _, shown = scaler.sizes()
    local on = wanted and step <= STEPS and height > 0 and shown > 0 and fits()
    if on == M.on() and not on then return end
    if on then
        local o = tune.values('lsfg')
        local model = older or o.model
        -- Ampliar la imagen no añade movimiento que analizar
        local flow = o.flow == 'auto' and math.min(1, height/shown) or tonumber(o.flow)/100
        mp.set_property('lsfg-version', model == '4' and '4' or '3.1')
        mp.set_property('lsfg-performance-mode', model == 'light' and 'performance' or 'quality')
        mp.set_property('lsfg-multiplier', step == 1 and o.frames or '2')
        mp.set_property_number('lsfg-flow-scale', math.max(0.25, step == 1 and flow or flow/2))
    end
    mp.set_property_bool('lsfg-enable', on)
    M.rate = nil
    restart()
end
function M.use(on)
    if not M.available then return end
    wanted = on
    apply()
end
-- Han cambiado las opciones, así que se intenta otra vez desde el principio
function M.retune()
    step, broken, older = 1, false, nil
    apply()
end
local function later()
    if timer then timer:kill() end
    timer = mp.add_timeout(0.4, apply)
end
local function lower(why)
    step = step+1
    apply()
    if step > STEPS then S.say(why..'  ·  Sigue la interpolación de mpv', 4) end
end
-- mpv no dice si la generación falla ni cuánto tarda. Se sabe por lo que cuenta en cada refresco.
local function check()
    if not M.on() then
        restart()
        if not timer then apply() end
        return
    end
    -- Parado no se presenta nada, y mpv pierde la sincronía mientras un fotograma dura más de medio segundo
    if mp.get_property_bool('core-idle', false) or not mp.get_property_bool('display-sync-active', false) then
        return restart()
    end
    local a = before
    if a and B.now()-a.at < 2 then return end
    local b = mp.get_property_native('lsfg-stats')
    if not b then return end
    b.at = B.now()
    before = b
    local shown = a and b.total-a.total or 0
    if shown <= 0 then return end
    local seconds = b.at-a.at
    M.rate = (b.unique_generated+b.unique_original-a.unique_generated-a.unique_original)/seconds
    if b.fallback-a.fallback > shown/2 then
        if mp.get_property('lsfg-version') == '4' then
            -- La versión anterior pide menos a la tarjeta y a la DLL
            older = '3.1'
            apply()
        else
            step, broken = STEPS, true
            lower('Lossless Scaling no funciona con este vídeo')
        end
    elseif shown/seconds < 0.9*mp.get_property_number('display-fps', 0) then
        late = late+1
        if late == 2 then lower('La tarjeta gráfica no llega a tiempo con Lossless Scaling') end
    else
        late = 0
    end
end
if M.available then
    for _, name in ipairs({'container-fps', 'speed', 'video-params/gamma'}) do
        mp.observe_property(name, 'native', later)
    end
    -- En otra pantalla pueden hacer falta menos imágenes
    mp.observe_property('display-fps', 'native', function()
        if not broken then step = 1 end
        later()
    end)
    -- Cada tamaño nuevo obliga a preparar todo otra vez, así que se espera a que la ventana deje de cambiar
    mp.observe_property('osd-dimensions', 'native', function()
        if M.on() then mp.set_property_bool('lsfg-enable', false) end
        later()
    end)
    -- Cambia al pausar, al esperar datos y al buscar
    mp.observe_property('core-idle', 'native', restart)
    mp.register_event('seek', restart)
    mp.add_periodic_timer(0.25, check)
end
return M
