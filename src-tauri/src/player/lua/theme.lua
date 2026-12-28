local cfg = require('base').cfg
local T = {G=require 'icons', TEXT='Segoe UI', BOLD='Segoe UI Semibold'}

function T.mix(a, b, t)
    local out = ''
    for i = 1, 5, 2 do
        local x, y = tonumber(a:sub(i, i+1), 16), tonumber(b:sub(i, i+1), 16)
        out = out..string.format('%02X', math.floor(x+(y-x)*t+0.5))
    end
    return out
end
local pink = cfg.accent:gsub('#', '')
local function skin(name)
    local dark = {fg='F9F8FB', dim='C1C1CB', accent=pink, on='17121A', panel='1C1C22', edge='313139', soft='2A2A32',
        solid='F9F8FB', solid_fg='111116', rail='A9A7B5', pause='F9F8FB', pause_fg='111116', knob=pink}
    if name == 'sakura' then
        local deep = T.mix(pink, '9E0038', 0.6)
        return {fg='2A1F29', dim='6F5F6C', accent=deep, on='FFFFFF', panel='FFF8FB', edge='EBD5DF', soft='F3E3EA',
            solid='2A1F29', solid_fg='FFFFFF', rail='E3B5C6', bar='FFF1F6', radius=40, shape='circle', pause=deep,
            pause_fg='FFFFFF', knob=deep}
    elseif name == 'candy' then
        dark.bar, dark.radius, dark.shape, dark.pause, dark.pause_fg = '2B1836', 34, 'circle', pink, '2B1836'
        dark.panel, dark.edge, dark.soft = '241530', '4B2F5A', '43294F'
    elseif name == 'manga' then
        dark.bar, dark.radius, dark.shape, dark.border = '1F0D38', 14, 'square', '08030F'
        dark.pause, dark.pause_fg, dark.knob, dark.dots = 'FFE03A', '17121A', 'FFE03A', true
        dark.panel, dark.edge, dark.soft = '1A0C2E', '4A2D72', '38215A'
    end
    return dark
end
T.skin = skin(cfg.skin)
T.over = skin('midnight')
T.C = T.skin
function T.with(colors, fn)
    T.C = colors
    fn()
    T.C = T.skin
end
return T
