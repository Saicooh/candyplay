local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local A = require 'actions'
local t = B.t
local minimum, maximum = B.min_speed, B.max_speed
local presets = {0.75, 1, 1.25, 1.5, 1.75, 2}
local marks = {minimum, 0.75, 1, 1.5, maximum}

local function slider(x, y, width)
    local C = T.C
    -- Keep 1× at the midpoint for both drawing and dragging.
    local function offset(value)
        local span = value < 1 and 1-minimum or maximum-1
        return width/2*(1+(value-1)/span)
    end
    local function set(fraction)
        local span = fraction < 0.5 and 1-minimum or maximum-1
        A.speed(1+(fraction*2-1)*span)
    end
    local fill = math.max(0, math.min(width, offset(S.speed)))
    local hover, focused = W.hit('panel:speed-slider', x-12, y-16, width+24, 32, nil,
        t('bar.speed', {rate=B.rate(S.speed)}), {
            x=x, w=width, thumb_x=x+fill, radius=8,
            set=set,
        })
    W.hits[#W.hits].order = 0
    if focused then W.ring(x-12, y-11, width+24, 22, 7) end
    D.rounded(x, y-3, width, 6, 3, C.rail, 115)
    if fill > 0 then D.rounded(x, y-3, fill, 6, 3, C.accent) end
    for _, value in ipairs(marks) do
        local px = x+offset(value)
        if value ~= minimum and value ~= maximum then
            D.rounded(px-1.5, y-1.5, 3, 3, 1.5, C.panel)
        end
        local align = value == minimum and 4 or value == maximum and 6 or 5
        D.label(px, y+24, B.rate(value), 15, C.dim, align, T.TEXT)
    end
    if hover or (S.drag and S.drag.id == 'panel:speed-slider') then
        D.rounded(x+fill-14, y-14, 28, 28, 14, C.accent, 200)
    end
    D.rounded(x+fill-8, y-8, 16, 16, 8, C.accent, 0, C.panel, 2)
end

return function(P)
    local width, C = 384, T.C
    local x, y = D.w-width-28, 26
    local room = D.h-y-(C.bar and 104 or 90)-(W.caption_space or 0)
    local compact, single = room < 262, room < 206
    local line = compact and 72 or 128
    local title = t('titles.speed')
    W.box(x, y, width, line+(single and 94 or 134))
    W.panel.single_row = single
    W.header(x, y, width, title, P.close)

    local mid, cy = x+(compact and width-137 or width/2), y+(compact and 31 or 82)
    local distance = compact and 56 or 76
    D.label(mid, cy, B.rate(S.speed), compact and 22 or 32, C.accent)
    local function step(dir, name, icon, limit)
        W.button('panel:speed-'..name, mid+distance*dir-17, cy-17, 34, 34, '',
            function() A.speed(S.speed+dir*0.05) end,
            {icon=icon, fill=C.soft, size=13, color=S.speed == limit and C.rail or C.fg,
                name=t(dir < 0 and 'panel.less' or 'panel.more', {name=title})})
    end
    step(-1, 'less', T.G.minus, minimum)
    step(1, 'more', T.G.add, maximum)
    slider(x+30, y+line, width-60)
    local columns, gap = single and 6 or 3, single and 6 or 8
    local stride = (width-44+gap)/columns
    for i, value in ipairs(presets) do
        local on, text = S.speed == value, B.rate(value)
        local left = x+22+stride*((i-1)%columns)
        local top = y+line+42+40*math.floor((i-1)/columns)
        W.button('panel:rate'..i, left, top, stride-gap, 34, text, function()
            P.close()
            A.speed(value)
        end, {fill=on and C.accent or C.soft, color=on and C.on or C.fg,
            name=on and t('speed.selected', {rate=text}) or text})
        W.hits[#W.hits].order = i
    end
end
