-- Los escaladores: qué archivos y parámetros usa cada uno, si este equipo ya los tiene preparados y cuánto tardan.
-- Direct3D necesita hasta unos segundos para compilarlos y mientras tanto el vídeo se congelaría. Por eso los
-- prepara otro mpv, pequeño y fuera de la pantalla, y aquí solo se leen de la caché que comparten.
local B = require 'base'
-- Relativo al directorio de la sesión, así que no importa cómo se llame el del usuario
local DIR = '../shaders/'
local M = {CACHE=DIR..'cache'}

local function flag(on) return on and '1' or '0' end
local function number(v) return (string.format('%.3f', v):gsub(',', '.')) end
-- Cada archivo solo puede aparecer una vez, así que la segunda pasada usa una red más pequeña
local SECOND = {M='S', L='S', VL='M', UL='L'}
local function anime4k(o)
    local small = SECOND[o.size]
    local restore = 'Restore_CNN_'..(o.mode:sub(1, 1) == 'B' and 'Soft_' or '')
    local list = {'Clamp_Highlights'}
    local function add(...) for _, name in ipairs({...}) do list[#list+1] = name end end
    if o.mode:sub(1, 1) == 'C' then add('Upscale_Denoise_CNN_x2_'..o.size)
    else add(restore..o.size, 'Upscale_CNN_x2_'..o.size) end
    if o.mode == 'AA' then add(restore..small) end
    add('AutoDownscalePre_x2', 'AutoDownscalePre_x4')
    if o.mode == 'BB' or o.mode == 'CA' then add(restore..small) end
    add('Upscale_CNN_x2_'..small)
    for i, name in ipairs(list) do list[i] = 'Anime4K_'..name end
    return list
end
-- `mark` es como se presenta en vo-passes y `from`, cuánto hay que ampliar para que haga algo.
-- Cambiar algo de `fixed` obliga a compilar otra vez. Lo de `live` se ve al momento.
local ENGINES = {
    -- Los modelos de ArtCNN doblan la imagen
    lines={mark='ArtCNN', from=1.3, files={'ArtCNN_C4F16'}},
    sharp={mark='ArtCNN', from=1.3, files={'ArtCNN_C4F16_DS'}},
    fsr={mark='FidelityFX', from=1, files={'FSR'}, fixed=function(o)
        return {UpscaleMode=flag(o.luma), rcasEnable=flag(o.sharpness > 0), rcasDenoise=flag(o.denoise),
            rcasAntiRinging=flag(o.halos), easuMaxScale=o.limit, easuFastFlat=flag(o.flat), FastLuma=flag(o.green), FastMath=flag(o.fast)}
    -- AMD mide la nitidez al revés, de 2 a 0
    end, live=function(o) return {Sharpness=number(2-o.sharpness/50)} end},
    nis={mark='NVIDIA', from=1, files={'NVScaler'}, live=function(o) return {Sharpness=number(o.sharpness/100)} end},
    sgsr={mark='Snapdragon', from=1, files={'SGSR'}, fixed=function(o) return {UseEdgeDirection=flag(o.direction)} end,
        live=function(o) return {EdgeSharpness=number(1+o.sharpness/100), EdgeThreshold=number(o.threshold)} end},
    -- Restaura las líneas aunque no se amplíe, salvo en el modo C, que solo tiene redes que amplían
    anime4k={mark='Anime4K', from=function(o) return o.mode == 'C' and 1.2 or 0 end, files=anime4k},
}
-- mpv escribe el blanco de la pantalla dentro de cada modelo compilado, y una ventana que no se ve no tiene
-- pantalla. Con el mismo valor en todas partes, lo que se prepara fuera sirve luego en cualquier monitor.
local WHITE = '203'
-- Con otra tarjeta u otra versión de mpv hay que volver a prepararlos
local key = (B.session.gpu or '')..' · '..mp.get_property('mpv-version', '')
local pending, used = {}, false

-- Lo que necesita mpv para usar un escalador con unas opciones. `id` cambia con lo que se compila.
function M.plan(mode, values)
    local engine = ENGINES[mode]
    local files, options, id = {}, {}, {}
    local from = type(engine.from) == 'function' and engine.from(values) or engine.from
    local names = type(engine.files) == 'function' and engine.files(values) or engine.files
    for i, name in ipairs(names) do files[i] = DIR..name..'.glsl' end
    if #names > 1 then id = {table.concat(names, ' ')} end
    for name, value in pairs(engine.fixed and engine.fixed(values) or {}) do
        options[names[1]..'/'..name] = value
        id[#id+1] = name..'='..value
    end
    table.sort(id)
    for name, value in pairs(engine.live and engine.live(values) or {}) do options[names[1]..'/'..name] = value end
    return {mode=mode, mark=engine.mark, from=from, files=files, options=options, id=table.concat({mode, unpack(id)}, ' ')}
end
function M.ready(plan)
    local cached = B.util.readdir(M.CACHE, 'files')
    return cached ~= nil and #cached > 0 and (B.read(DIR..'ready.json') or {})[plan.id] == key
end
function M.mark(plan)
    local ready = B.read(DIR..'ready.json') or {}
    ready[plan.id] = key
    B.write(DIR..'ready.json', ready)
end
-- Copia que se ejecuta siempre. La original solo lo hace si la ventana es mayor que el vídeo.
function M.always(plan)
    for i, file in ipairs(plan.files) do
        local from = io.open(file, 'rb')
        if not from then return end
        plan.files[i] = 'always-'..plan.mode..i..'.glsl'
        local to = io.open(plan.files[i], 'wb')
        to:write((from:read('*a'):gsub('//!WHEN[^\n]*\n', '')))
        from:close()
        to:close()
    end
    return plan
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
-- Sin plan vuelve al escalado de mpv
function M.use(plan)
    used = plan ~= nil
    white()
    if not plan then return mp.commandv('change-list', 'glsl-shaders', 'clr', '') end
    if next(plan.options) then mp.set_property_native('glsl-shader-opts', plan.options) end
    mp.set_property_native('glsl-shaders', plan.files)
end
function M.preparing(plan) return plan ~= nil and pending[plan.id] == true end
function M.prepare(plan, done)
    if pending[plan.id] then return end
    if not B.session.mpv then return done(false) end
    pending[plan.id] = true
    local args = {B.session.mpv, '--no-config', '--load-scripts=no', '--no-terminal', '--ao=null', '--no-border', '--focus-on=never',
        '--show-in-taskbar=no', '--geometry=320x180+20000+20000', '--priority=belownormal', '--gpu-shader-cache-dir='..M.CACHE,
        '--hdr-reference-white='..WHITE}
    for _, file in ipairs(plan.files) do args[#args+1] = '--glsl-shaders-append='..file end
    for name, value in pairs(plan.options) do args[#args+1] = '--glsl-shader-opts-append='..name..'='..value end
    args[#args+1] = '--'
    args[#args+1] = 'av://lavfi:testsrc2=size=128x72:rate=24:duration=0.2'
    mp.command_native_async({name='subprocess', playback_only=false, capture_stdout=false, capture_stderr=false, args=args},
        function(ok, result)
            pending[plan.id] = nil
            ok = ok and result.status == 0
            if ok then M.mark(plan) end
            done(ok)
        end)
end
-- Milisegundos de tarjeta gráfica por imagen, y si el escalador se está ejecutando de verdad
function M.cost(plan, which)
    local sum, running = 0, false
    for _, pass in ipairs((mp.get_property_native('vo-passes') or {}).fresh or {}) do
        sum = sum+(pass[which or 'avg'] or 0)
        if plan and (pass.desc or ''):find(plan.mark, 1, true) then running = true end
    end
    return sum/1e6, running
end
return M
