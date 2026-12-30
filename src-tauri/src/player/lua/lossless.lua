local B = require 'base'
local S = require 'state'
local scaler = require 'scaler'
local tune = require 'tune'
-- `why` says what is missing when this computer can't use it.
local M = {available=B.session.lossless == true, why=B.session.losslessWhy}
local t = B.t
-- Retry at 2x with half the flow scale, subject to the 25% minimum.
local STEPS = 2
local wanted, step, broken = false, 1, false
local older
local timer, before
local late = 0

function M.on() return M.available and mp.get_property_bool('lsfg-enable', false) end
-- Older DLLs can report version 3.1 even when version 4 was requested.
function M.model()
    local model = older or tune.values('lsfg').model
    local real = (mp.get_property_native('lsfg-stats') or {}).version
    return model == '4' and real == '3.1' and real or model
end
function M.name() return tune.name('lsfg', 'model', M.model()) end
local function fits()
    local hz = mp.get_property_number('display-fps', 0)
    local fps = mp.get_property_number('container-fps') or mp.get_property_number('estimated-vf-fps', 0)
    local gamma = mp.get_property('video-params/gamma')
    return fps > 0 and hz/fps/S.speed >= 1.5 and gamma ~= 'pq' and gamma ~= 'hlg'
end
local function restart() before, late = nil, 0 end
local function apply()
    if timer then timer:kill(); timer = nil end
    local _, height, _, shown = scaler.sizes()
    local on = wanted and step <= STEPS and height > 0 and shown > 0 and fits()
    if on == M.on() and not on then return end
    if on then
        local o = tune.values('lsfg')
        local model = older or o.model
        -- Limit automatic motion analysis to the source resolution when upscaling.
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
    if step > STEPS then S.say(t('lossless.stopped', {reason=why}), 4) end
end
local function check()
    if not M.on() then
        restart()
        if not timer then apply() end
        return
    end
    -- Only compare counters across uninterrupted, display-synced playback.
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
            older = '3.1'
            apply()
        else
            step, broken = STEPS, true
            lower(t('lossless.broken'))
        end
    elseif shown/seconds < 0.9*mp.get_property_number('display-fps', 0) then
        late = late+1
        if late == 2 then lower(t('graphics.late', {name='Lossless Scaling'})) end
    else
        late = 0
    end
end
if M.available then
    for _, name in ipairs({'container-fps', 'speed', 'video-params/gamma'}) do
        mp.observe_property(name, 'native', later)
    end
    mp.observe_property('display-fps', 'native', function()
        if not broken then step = 1 end
        later()
    end)
    -- Wait for resizing to settle before rebuilding the frame generation resources.
    mp.observe_property('osd-dimensions', 'native', function()
        if M.on() then mp.set_property_bool('lsfg-enable', false) end
        later()
    end)
    mp.observe_property('core-idle', 'native', restart)
    mp.register_event('seek', restart)
    mp.add_periodic_timer(0.25, check)
end
return M
