-- Escalado de los vídeos más pequeños que la pantalla. Normal es el de mpv y los demás son sombreadores.
local B = require 'base'
local S = require 'state'
local models = require 'models'
local tune = require 'tune'
local M = {ORDER={'off', 'lines', 'sharp', 'fsr', 'nis', 'sgsr', 'anime4k'},
    NAMES={off='Normal', lines='Definido', sharp='Nítido', fsr='FSR', nis='NIS', sgsr='SGSR', anime4k='Anime4K'}}
M.wanted = S.choice.scale or B.cfg.scale
if not M.NAMES[M.wanted] then M.wanted = 'off' end
local last = M.wanted ~= 'off' and M.wanted or 'lines'
local applied, check, wait

function M.sizes()
    local o = mp.get_property_native('osd-dimensions') or {}
    return mp.get_property_number('width', 0), mp.get_property_number('height', 0),
        (o.w or 0)-(o.ml or 0)-(o.mr or 0), (o.h or 0)-(o.mt or 0)-(o.mb or 0)
end
-- Cada escalador necesita ampliar un mínimo para ejecutarse
local function enough(to)
    local w, h, a, b = M.sizes()
    local from = to and to.from or 1
    return w > 0 and h > 0 and a > from*w and b > from*h
end
function M.budget()
    local fps = mp.get_property_number('container-fps', 24)
    return 1000/math.max(1, fps)/S.speed
end
-- Lo que corresponde a lo elegido y a sus opciones
local function plan() return M.wanted ~= 'off' and models.plan(M.wanted, tune.values(M.wanted)) or nil end
function M.useful() return enough(plan()) end
function M.preparing() return models.preparing(plan()) end
function M.cost() return models.cost(applied) end
local function apply(to)
    if not to and not applied then return end
    applied = to
    models.use(to)
end
local function reject(why)
    apply(nil)
    M.rejected, M.wanted, M.problem = M.wanted, 'off', why
    S.say(why..'  ·  Sigue Normal', 4)
end
-- Lo elegido puede ser demasiado para este equipo. Es mejor renunciar que perder imágenes.
function M.verify()
    if check then check:kill(); check = nil end
    if not applied then return end
    check = mp.add_timeout(3, function()
        if not applied then return end
        if S.pause or not enough(applied) or mp.get_property_bool('window-minimized', false) then return M.verify() end
        local ms, running = M.cost()
        if running and ms <= 0.7*M.budget() then return end
        -- Si ya se ha elegido otra cosa y se está preparando, basta con dejar de usar esto
        local now, name = plan(), M.NAMES[applied.mode]
        if not now or now.id ~= applied.id then return apply(nil) end
        reject((running and 'La tarjeta gráfica no llega a tiempo con ' or 'Esta tarjeta gráfica no puede usar ')..name)
    end)
end
-- Avisa de lo que hace, salvo que se esté viendo en el panel de opciones
local function start(quiet, silent)
    local to, name = plan(), M.NAMES[M.wanted]
    if not to or models.ready(to) then
        apply(to)
        M.verify()
        if quiet then return end
        return S.say('Escalado  ·  '..name..(to and not M.useful() and '  ·  Este vídeo casi no se amplía' or ''), 2)
    end
    if not quiet then S.say('Preparando '..name..' por primera vez…', 3) end
    models.prepare(to, function(ok)
        S.dirty = true
        -- Mientras tanto pudo elegirse otra cosa. La nitidez no cambia lo que se ha preparado.
        local now = plan()
        if not now or now.id ~= to.id then return end
        if not ok then return reject('No se pudo preparar '..name) end
        apply(now)
        M.verify()
        if not silent then S.say('Escalado  ·  '..name..' listo', 2.5) end
    end)
end
function M.set(mode)
    if mode ~= 'off' then last = mode end
    M.wanted, M.problem, M.rejected = mode, nil, nil
    S.choice.scale, S.changed = mode, true
    S.save()
    start(false)
end
-- El escalador al que se le pueden cambiar las opciones, aunque se haya descartado por ellas
function M.tuned() return M.rejected or M.wanted end
-- Han cambiado las opciones del escalador
function M.retune()
    if wait then wait:kill(); wait = nil end
    M.wanted, M.problem, M.rejected = M.tuned(), nil, nil
    local to = plan()
    if not to then return end
    if applied and applied.id == to.id then return apply(to) end
    -- Pasar por varios valores seguidos no debe preparar cada uno
    wait = mp.add_timeout(0.4, function() wait = nil; start(true, true) end)
end
function M.toggle() M.set(M.wanted == 'off' and last or 'off') end
-- Lo que se está viendo, que puede no ser lo elegido
function M.active() return applied and enough(applied) and applied.mode or 'off' end
start(true)
return M
