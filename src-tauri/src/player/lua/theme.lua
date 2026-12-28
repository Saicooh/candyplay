-- Colores de cada skin e iconos.
local cfg = require('base').cfg
local T = {ICONS='Segoe MDL2 Assets', TEXT='Segoe UI', BOLD='Segoe UI Semibold'}

local function utf(c)
    return string.char(0xE0 + math.floor(c/4096), 0x80 + math.floor(c/64)%64, 0x80 + c%64)
end
T.G = {back=utf(0xE72B), volume=utf(0xE767), mute=utf(0xE74F), next=utf(0xE893), play=utf(0xF5B0), pause=utf(0xE769), full=utf(0xE740),
    minimize=utf(0xE921), maximize=utf(0xE922), share=utf(0xE72D),
    window=utf(0xE73F), cc=utf(0xE7F0), more=utf(0xE712), close=utf(0xE711), check=utf(0xE73E), right=utf(0xE76C), left=utf(0xE76B), sliders=utf(0xE9E9),
    down=utf(0xE70D), up=utf(0xE70E), add=utf(0xE710), minus=utf(0xE738), retry=utf(0xE72C), undo=utf(0xE7A7), info=utf(0xE946),
    speed=utf(0xEC4A), moon=utf(0xE708), camera=utf(0xE722), help=utf(0xE897), chart=utf(0xE9D9), unplug=utf(0xE8CD),
    list=utf(0xE8FD), queue=utf(0xE90B), float=utf(0xE8A7), flag=utf(0xE7C1), cut=utf(0xE8C6), search=utf(0xE721), clock=utf(0xE823), scale=utf(0xE799), screen=utf(0xE7F4)}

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
    local dark = {fg='FFFFFF', dim='B5B5C0', accent=pink, on='17121A', panel='1B1B21', edge='3B3B44', soft='34343C',
        solid='FFFFFF', solid_fg='17121A', rail='A9A7B5', pause=pink, knob=pink}
    if name == 'sakura' then
        local deep = T.mix(pink, '9E0038', 0.6)
        return {fg='2A1F29', dim='6F5F6C', accent=deep, on='FFFFFF', panel='FFF8FB', edge='EBD5DF', soft='F3E3EA',
            solid='2A1F29', solid_fg='FFFFFF', rail='E3B5C6', bar='FFF1F6', radius=40, shape='circle', pause=deep,
            pause_fg='FFFFFF', knob=deep}
    elseif name == 'candy' then
        dark.bar, dark.radius, dark.shape, dark.pause_fg = '2B1836', 34, 'circle', '2B1836'
        dark.panel, dark.edge, dark.soft = '241530', '4B2F5A', '43294F'
    elseif name == 'manga' then
        dark.bar, dark.radius, dark.shape, dark.border = '1F0D38', 14, 'square', '08030F'
        dark.pause, dark.pause_fg, dark.knob, dark.dots = 'FFE03A', '17121A', 'FFE03A', true
        dark.panel, dark.edge, dark.soft = '1A0C2E', '4A2D72', '38215A'
    end
    return dark
end
T.skin = skin(cfg.skin)
T.over = skin('midnight') -- El título y «Saltar introducción» van directamente sobre la imagen
T.C = T.skin
-- Dibuja con los colores de encima de la imagen y vuelve a los de la skin
function T.with(colors, fn)
    T.C = colors
    fn()
    T.C = T.skin
end
return T
