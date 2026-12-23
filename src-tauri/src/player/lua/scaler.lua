-- Escalado de los vídeos más pequeños que la pantalla. Normal es el de mpv y los otros dos usan ArtCNN.
local B = require 'base'
local S = require 'state'
local models = require 'models'
local M = {ORDER={'off', 'lines', 'sharp'}, NAMES={off='Normal', lines='Definido', sharp='Nítido'}}
M.wanted = S.choice.scale or B.cfg.scale
if not M.NAMES[M.wanted] then M.wanted = 'off' end
local last = M.wanted ~= 'off' and M.wanted or 'lines'
local applied, check = 'off', nil

function M.sizes()
    local o = mp.get_property_native('osd-dimensions') or {}
    return mp.get_property_number('width', 0), mp.get_property_number('height', 0),
        (o.w or 0)-(o.ml or 0)-(o.mr or 0), (o.h or 0)-(o.mt or 0)-(o.mb or 0)
end
-- Los modelos doblan la imagen, así que solo se ejecutan si se amplía más de 1,3 veces
function M.useful()
    local w, h, a, b = M.sizes()
    return w > 0 and h > 0 and a > 1.3*w and b > 1.3*h
end
function M.budget()
    local fps = mp.get_property_number('container-fps', 24)
    return 1000/math.max(1, fps)/S.speed
end
local function apply(mode)
    if applied == mode then return end
    applied = mode
    models.use(mode ~= 'off' and models.file(mode) or nil)
end
local function reject(why)
    apply('off')
    M.wanted, M.problem = 'off', why
    S.say(why..'  ·  Sigue Normal', 4)
end
-- Lo elegido puede ser demasiado para este equipo. Es mejor renunciar que perder imágenes.
function M.verify()
    if check then check:kill(); check = nil end
    if applied == 'off' then return end
    check = mp.add_timeout(3, function()
        if S.pause or not M.useful() or mp.get_property_bool('window-minimized', false) then return M.verify() end
        local ms, running = models.cost()
        if not running then reject('Esta tarjeta gráfica no puede usar '..M.NAMES[applied])
        elseif ms > 0.7*M.budget() then reject('La tarjeta gráfica no llega a tiempo con '..M.NAMES[applied]) end
    end)
end
local function start(quiet)
    local mode = M.wanted
    local name = M.NAMES[mode]
    if mode == 'off' or models.ready(mode) then
        apply(mode)
        M.verify()
        if quiet then return end
        return S.say('Escalado  ·  '..name..(mode ~= 'off' and not M.useful() and '  ·  Este vídeo casi no se amplía' or ''), 2)
    end
    if not quiet then S.say('Preparando '..name..' por primera vez…', 3) end
    models.prepare(mode, function(ok)
        S.dirty = true
        if M.wanted ~= mode then return end
        if not ok then return reject('No se pudo preparar '..name) end
        apply(mode)
        M.verify()
        S.say('Escalado  ·  '..name..' listo', 2.5)
    end)
end
function M.set(mode)
    if mode ~= 'off' then last = mode end
    M.wanted, M.problem = mode, nil
    S.choice.scale, S.changed = mode, true
    S.save()
    start(false)
end
function M.toggle() M.set(M.wanted == 'off' and last or 'off') end
-- Lo que se está viendo, que puede no ser lo elegido
function M.active() return applied ~= 'off' and M.useful() and applied or 'off' end
start(true)
return M
