-- Los modelos de ArtCNN: dónde están, si este equipo ya los tiene preparados y cuánto tardan.
-- Direct3D necesita unos segundos para compilarlos y mientras tanto el vídeo se congelaría. Por eso los
-- prepara otro mpv, pequeño y fuera de la pantalla, y aquí solo se leen de la caché que comparten.
local B = require 'base'
local FILES = {lines='ArtCNN_C4F16', sharp='ArtCNN_C4F16_DS'}
-- Relativo al directorio de la sesión, así que no importa cómo se llame el del usuario
local DIR = '../shaders/'
local M = {CACHE=DIR..'cache'}
-- mpv escribe el blanco de la pantalla dentro de cada modelo compilado, y una ventana que no se ve no tiene
-- pantalla. Con el mismo valor en todas partes, lo que se prepara fuera sirve luego en cualquier monitor.
local WHITE = '203'
-- Con otra tarjeta u otra versión de mpv hay que volver a prepararlos
local key = (B.session.gpu or '')..' · '..mp.get_property('mpv-version', '')
local pending, used = {}, false

function M.file(mode) return DIR..FILES[mode]..'.glsl' end
function M.ready(mode)
    local cached = B.util.readdir(M.CACHE, 'files')
    return cached ~= nil and #cached > 0 and (B.read(DIR..'ready.json') or {})[mode] == key
end
function M.mark(mode)
    local ready = B.read(DIR..'ready.json') or {}
    ready[mode] = key
    B.write(DIR..'ready.json', ready)
end
-- Copia que se ejecuta siempre. La original solo lo hace si la ventana es mayor que el vídeo.
function M.always(mode)
    local name = 'always-'..mode..'.glsl'
    local from = io.open(M.file(mode), 'rb')
    if not from then return end
    local to = io.open(name, 'wb')
    to:write((from:read('*a'):gsub('//!WHEN[^\n]*\n', '')))
    from:close()
    to:close()
    return name
end
-- Con un vídeo o una pantalla HDR el valor fijo cambiaría el brillo. Ahí se respeta el suyo aunque haya que compilar.
local function white()
    local fixed = used
    for _, name in ipairs({'video-params/gamma', 'video-target-params/gamma'}) do
        local gamma = mp.get_property(name)
        if gamma == 'pq' or gamma == 'hlg' then fixed = false end
    end
    mp.set_property('hdr-reference-white', fixed and WHITE or 'auto')
end
mp.observe_property('video-params/gamma', 'string', white)
mp.observe_property('video-target-params/gamma', 'string', white)
-- Sin archivo vuelve al escalado de mpv
function M.use(file)
    used = file ~= nil
    mp.commandv('change-list', 'glsl-shaders', 'clr', '')
    white()
    if file then mp.commandv('change-list', 'glsl-shaders', 'append', file) end
end
function M.preparing(mode) return pending[mode] == true end
function M.prepare(mode, done)
    if pending[mode] then return end
    local shader = B.session.mpv and M.always(mode)
    if not shader then return done(false) end
    pending[mode] = true
    mp.command_native_async({name='subprocess', playback_only=false, capture_stdout=false, capture_stderr=false, args={
        B.session.mpv, '--no-config', '--load-scripts=no', '--no-terminal', '--ao=null', '--no-border', '--focus-on=never',
        '--show-in-taskbar=no', '--geometry=160x90+20000+20000', '--priority=belownormal', '--gpu-shader-cache-dir='..M.CACHE,
        '--hdr-reference-white='..WHITE, '--glsl-shaders-append='..shader, '--', 'av://lavfi:testsrc2=size=128x72:rate=24:duration=0.2'}},
        function(ok, result)
            pending[mode] = nil
            ok = ok and result.status == 0
            if ok then M.mark(mode) end
            done(ok)
        end)
end
-- Milisegundos de tarjeta gráfica por imagen, y si el modelo se está ejecutando de verdad
function M.cost(which)
    local sum, running = 0, false
    for _, pass in ipairs((mp.get_property_native('vo-passes') or {}).fresh or {}) do
        sum = sum+(pass[which or 'avg'] or 0)
        if (pass.desc or ''):find('ArtCNN', 1, true) then running = true end
    end
    return sum/1e6, running
end
return M
