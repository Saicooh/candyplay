-- A second mpv process warms the shared shader cache to avoid compiling during playback.
local B = require 'base'
local DIR = '../shaders/'
local M = {CACHE=DIR..'cache'}

local function flag(on) return on and '1' or '0' end
local function number(v) return (string.format('%.3f', v):gsub(',', '.')) end
-- Use a smaller network on the second pass to avoid loading the same shader twice.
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
-- `mark` identifies the shader in vo-passes. `from` sets the minimum scale factor.
-- Include `fixed` options in the cache key. Apply `live` options without recompiling.
local ENGINES = {
    lines={mark='ArtCNN', from=1.3, files={'ArtCNN_C4F16'}},
    sharp={mark='ArtCNN', from=1.3, files={'ArtCNN_C4F16_DS'}},
    fsr={mark='FidelityFX', from=1, files={'FSR'}, fixed=function(o)
        return {UpscaleMode=flag(o.luma), rcasEnable=flag(o.sharpness > 0), rcasDenoise=flag(o.denoise),
            rcasAntiRinging=flag(o.halos), easuMaxScale=o.limit, easuFastFlat=flag(o.flat), FastLuma=flag(o.green), FastMath=flag(o.fast)}
    -- FSR sharpness runs from 2 (softest) to 0 (sharpest).
    end, live=function(o) return {Sharpness=number(2-o.sharpness/50)} end},
    nis={mark='NVIDIA', from=1, files={'NVScaler'}, live=function(o) return {Sharpness=number(o.sharpness/100)} end},
    sgsr={mark='Snapdragon', from=1, files={'SGSR'}, fixed=function(o) return {UseEdgeDirection=flag(o.direction)} end,
        live=function(o) return {EdgeSharpness=number(1+o.sharpness/100), EdgeThreshold=number(o.threshold)} end},
    -- Mode C has no restoration pass at native resolution.
    anime4k={mark='Anime4K', from=function(o) return o.mode == 'C' and 1.2 or 0 end, files=anime4k},
}
-- Use the same SDR reference white for offscreen compilation and playback so the cache matches.
local WHITE = '203'
local key = (B.session.gpu or '')..' · '..mp.get_property('mpv-version', '')
local pending, used = {}, false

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
-- Strip the size conditions so the benchmark runs the shader even in a small window.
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
-- Let mpv choose the reference white for HDR to preserve brightness.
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
    local args = {B.session.mpv, '--no-config', '--load-scripts=no', '--ytdl=no', '--no-terminal', '--ao=null', '--no-border', '--focus-on=never',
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
-- Return GPU milliseconds per frame and whether the requested shader ran.
function M.cost(plan, which)
    local sum, running = 0, false
    for _, pass in ipairs((mp.get_property_native('vo-passes') or {}).fresh or {}) do
        sum = sum+(pass[which or 'avg'] or 0)
        if plan and (pass.desc or ''):find(plan.mark, 1, true) then running = true end
    end
    return sum/1e6, running
end
return M
