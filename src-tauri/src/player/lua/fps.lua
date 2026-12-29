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
    -- The container rate can be missing or differ from the current frame rate.
    if measured > 0 and math.abs(measured-fps) > 0.05*fps then fps = measured end
    return fps*S.speed
end
function M.measure()
    if not S.fps then return end
    M.base = M.base or source()
    if mp.get_property_bool('core-idle', false) then before = nil; return end
    local stats = lossless.on() and mp.get_property_native('lsfg-stats')
    local a, b = before, {at=B.now(), images=stats and stats.unique_generated+stats.unique_original,
        lost=mp.get_property_number('frame-drop-count', 0)+mp.get_property_number('decoder-frame-drop-count', 0)}
    before = b
    local seconds = a and b.at-a.at
    M.base = math.max(0, source()-(a and math.max(0, b.lost-a.lost)/seconds or 0))
    if not b.images then M.shown = nil
    -- mpv can reset the frame counters on seek.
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
    return lossless.on() and M.shown and text..string.format(' → %.0f', M.shown) or text
end
local last, width
function M.draw(x, y)
    local text = M.text()
    if not text then return end
    local method = lossless.on() and 'Lossless Scaling' or
        (mp.get_property_bool('interpolation', false) and 'mpv' or B.t('modes.original'))
    local suffix = ' '..B.t('more.fpsUnit')..' ('..method..')'
    if last ~= text..suffix then
        last = text..suffix
        width = D.text_width(text, 17)+D.text_width(suffix, 14)+31
    end
    T.with(T.over, function()
        D.rounded(x, y, width, 28, 7, T.C.panel, 50)
        D.pair(x+11, y+13, text, 17, suffix, 14, 'FFFFFF', 'C4C4CE')
    end)
end
mp.register_event('seek', function() before = nil end)
mp.add_periodic_timer(1, M.measure)
return M
