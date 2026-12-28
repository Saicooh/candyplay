-- Original o Fluido, y la comparación del mismo fragmento en los dos modos.
local B = require 'base'
local S = require 'state'
local scaler = require 'scaler'
local lossless = require 'lossless'
local M = {wanted=B.session.smooth}
local t = B.t

function M.on() return mp.get_property_bool('interpolation', false) end
-- En Original, mpv solo presenta el OSD al llegar otro fotograma del vídeo.
-- Mientras se usan los controles, repetir el fotograma a la frecuencia de la
-- pantalla deja actualizar la interfaz sin interpolar ni cambiar el audio.
local controls = false
local function sync(smooth)
    mp.set_property('video-sync', smooth and 'display-resample' or controls and 'display-vdrop' or 'audio')
end
function M.controls(visible)
    if controls == visible then return end
    controls = visible
    if not M.on() then sync(false) end
end
local function apply(on)
    sync(on)
    mp.set_property_bool('interpolation', on)
    lossless.use(on)
end
-- Quién hace las imágenes intermedias
function M.engine() return lossless.on() and lossless.name() or t('smooth.interpolation') end
local function reason()
    if not mp.get_property_number('display-fps') then
        return t('smooth.noDisplayRate')
    elseif (mp.get_property_number('container-fps') or 0) <= 0 then
        return t('smooth.noVideoRate')
    end
    return t('smooth.noSync')
end
-- Lo solicitado y lo que mpv consigue activar pueden ser distintos.
local check
function M.verify()
    if check then check:kill() end
    check = mp.add_timeout(2.5, function()
        if not M.on() or S.card then return end
        if S.pause or mp.get_property_bool('window-minimized', false) then return M.verify() end
        if not mp.get_property_bool('display-sync-active', false) then
            S.card = {kind='fluid', reason=reason()}
            S.dirty = true
            apply(false)
        end
    end)
end
function M.set(on, quiet)
    M.wanted = on
    S.choice.smooth = on
    S.changed = true
    apply(on)
    if on then M.verify() end
    if not quiet then S.say(on and t('modes.smooth')..' · '..M.engine() or t('modes.original')) end
    S.save()
end
-- Cómo se está mostrando la imagen, para acompañar a un defecto marcado
function M.profile()
    local hwdec = mp.get_property('hwdec-current') or 'no'
    local scale = scaler.active()
    local mode = lossless.on() and t('modes.smoothWith', {model=lossless.name()}) or t(M.on() and 'modes.smooth' or 'modes.original')
    return table.concat({mode, mp.get_property_number('height', 0)..'p'..(scale ~= 'off' and ' '..scaler.NAMES[scale] or ''),
        mp.get_property('video-format') or '', hwdec ~= 'no' and 'GPU '..hwdec or 'CPU'}, ' · ')
end

-- Al abrir ya se pidió a mpv el modo elegido, pero no la generación de imágenes
lossless.use(M.wanted)

function M.stop_compare()
    local compare = S.compare
    if not compare then return end
    if compare.running then mp.commandv('seek', compare.b, 'absolute+exact') end
    S.compare = nil
    if compare.resume then mp.set_property_bool('pause', false) end
end
function M.replay(on)
    if on ~= nil and on ~= M.on() then M.set(on, true) end
    S.compare.running, S.compare.armed = true, false
    mp.commandv('seek', S.compare.a, 'absolute+exact')
    mp.set_property_bool('pause', false)
end
function M.open_compare()
    local b = S.position
    S.compare = {a=math.max(0, b-10), b=b, resume=not S.pause}
    S.panel, S.scroll = 'smooth', 0
    mp.set_property_bool('pause', true)
end
mp.observe_property('time-pos', 'number', function(_, v)
    local compare = S.compare
    if not (compare and compare.running and v) then return end
    -- Hasta que el salto se completa todavía llega la posición anterior
    if v < compare.b-0.1 then compare.armed = true end
    if compare.armed and v >= compare.b-0.02 then
        compare.running = false
        mp.set_property_bool('pause', true)
        mp.commandv('seek', compare.b, 'absolute+exact')
    end
end)
return M
