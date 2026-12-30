-- ASS drawing coordinates use the unscaled layout size.
local B = require 'base'
local T = require 'theme'
local D = {data={}, w=980, h=525, scale=1}

D.opacity = 1
local function alpha_hex(alpha)
    return string.format('%02X', 255-math.floor((255-(alpha or 0))*D.opacity+0.5))
end
local function put(s)
    if D.clip then s = D.clip..s end
    if D.opacity < 1 then
        s = s:gsub('\\1a&H(%x%x)&', function(a) return '\\1a&H'..alpha_hex(tonumber(a, 16))..'&' end)
        s = '{\\alpha&H'..alpha_hex(0)..'&}'..s
    end
    D.data[#D.data+1] = s
end
D.put = put
local function bgr(hex) return hex:sub(5, 6)..hex:sub(3, 4)..hex:sub(1, 2) end
-- The `_to` functions write to another layer, with its own list.
function D.shape_to(sink, x, y, path, color, alpha, border, thick)
    sink(string.format('{\\an7\\pos(%.3f,%.3f)\\shad0\\bord%g\\3c&H%s&\\1c&H%s&\\1a&H%02X&\\p1}%s{\\p0}', x, y,
        border and (thick or 1) or 0, bgr(border or color), bgr(color), alpha or 0, path))
end
local function shape(...) D.shape_to(put, ...) end
D.shape = shape
function D.rounded_to(sink, x, y, a, b, r, color, alpha, border, thick)
    r = math.min(r, a/2, b/2)
    local k = r*0.45
    D.shape_to(sink, x, y, string.format(
        'm %.1f 0 l %.1f 0 b %.1f 0 %.1f %.1f %.1f %.1f l %.1f %.1f b %.1f %.1f %.1f %.1f %.1f %.1f l %.1f %.1f b %.1f %.1f 0 %.1f 0 %.1f l 0 %.1f b 0 %.1f %.1f 0 %.1f 0',
        r, a-r, a-k, a, k, a, r, a, b-r, a, b-k, a-k, b, a-r, b, r, b, k, b, b-k, b-r, r, k, k, r), color, alpha, border, thick)
end
function D.rounded(...) D.rounded_to(put, ...) end
function D.rect(x, y, a, b, color, alpha)
    shape(x, y, string.format('m 0 0 l %.3f 0 %.3f %.3f 0 %.3f', a, a, b, b), color, alpha)
end
function D.label(x, y, text, size, color, align, font)
    put(string.format('{\\an%d\\pos(%.1f,%.1f)\\fn%s\\fs%d\\bord0\\shad0\\1c&H%s&\\q2}%s', align or 5, x, y,
        font or T.BOLD, size or 18, bgr(color or T.C.fg), B.clean(text)))
end
function D.label_to(sink, x, y, text, size, color, opacity)
    sink(string.format('{\\an5\\pos(%.1f,%.1f)\\fn%s\\fs%d\\bord0\\shad0\\1c&H%s&\\1a&H%02X&\\q2}%s', x, y, T.BOLD, size, bgr(color),
        255-math.floor(255*opacity+0.5), B.clean(text)))
end
-- Measure with libass using the same font as the tooltip.
local ruler
function D.text_width(text, size)
    if not ruler then
        ruler = mp.create_osd_overlay('ass-events')
        ruler.hidden, ruler.compute_bounds = true, true
        ruler.res_x, ruler.res_y = 1280, 720
    end
    ruler.data = string.format('{\\an7\\pos(0,0)\\fn%s\\fs%d\\bord0\\shad0\\q2}%s', T.BOLD, size, B.clean(text))
    local box = ruler:update()
    if box and box.x1 > box.x0 then return math.ceil(box.x1-box.x0) end
    return math.ceil(B.length(text)*size*0.46)
end
-- libass rounds that box up to its own tiles. Where a mark after the text falls is exact, and it counts the last
-- space too. A text wider than the window measures at least the window.
local exact, widths, measured = nil, {}, 0
local function mark(text, size, font)
    exact.data = string.format('{\\an7\\pos(0,0)\\fn%s\\fs%d\\bord0\\shad0\\q2}%s |', font, size, text)
    local box = exact:update()
    return box and box.x1 > box.x0 and box.x1
end
function D.advance(text, size, font)
    font = font or T.BOLD
    local key = table.concat({D.scale, size, font, text}, ' ')
    if not widths[key] then
        if not exact then
            exact = mp.create_osd_overlay('ass-events')
            exact.hidden, exact.compute_bounds = true, true
        end
        if measured > 300 then widths, measured = {}, 0 end
        exact.res_x, exact.res_y = D.w, D.h
        local full = mark(B.clean(text), size, font)
        widths[key] = full and (full >= D.w-1 and D.w or full-mark('', size, font)) or B.length(text)*size*0.46
        measured = measured+1
    end
    return widths[key]
end
-- Icon size includes the original SVG padding.
function D.glyph(x, y, code, size, color, align)
    size = size or 21
    local scale = size*100/24
    put(string.format('{\\an7\\pos(%.2f,%.2f)\\fscx%.2f\\fscy%.2f\\bord0\\shad0\\1c&H%s&\\p4}%s{\\p0}',
        align == 4 and x or x-size/2, y-size/2, scale, scale, bgr(color or T.C.fg), code))
end
function D.pair(x, y, first, size, second, small, color, dim)
    put(string.format('{\\an4\\pos(%.1f,%.1f)\\fn%s\\fs%d\\bord0\\shad0\\1c&H%s&\\q2}%s{\\fn%s\\fs%d\\1c&H%s&}%s', x, y, T.BOLD, size,
        bgr(color), B.clean(first), T.TEXT, small, bgr(dim), B.clean(second)))
end
return D
