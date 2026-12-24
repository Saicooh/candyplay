-- Formas y texto en ASS. Las coordenadas son las del diseño, sin escalar.
local B = require 'base'
local T = require 'theme'
local D = {data={}, w=980, h=525, scale=1}

-- La opacidad se calcula en cada fotograma, también para trazos y letras.
D.opacity = 1
local function alpha_hex(alpha)
    return string.format('%02X', 255-math.floor((255-(alpha or 0))*D.opacity+0.5))
end
local function put(s)
    if D.opacity < 1 then
        s = s:gsub('\\1a&H(%x%x)&', function(a) return '\\1a&H'..alpha_hex(tonumber(a, 16))..'&' end)
        s = '{\\alpha&H'..alpha_hex(0)..'&}'..s
    end
    D.data[#D.data+1] = s
end
local function bgr(hex) return hex:sub(5, 6)..hex:sub(3, 4)..hex:sub(1, 2) end
local function shape(x, y, path, color, alpha, border, thick)
    put(string.format('{\\an7\\pos(%.3f,%.3f)\\shad0\\bord%g\\3c&H%s&\\1c&H%s&\\1a&H%02X&\\p1}%s{\\p0}', x, y,
        border and (thick or 1) or 0, bgr(border or color), bgr(color), alpha or 0, path))
end
D.shape = shape
function D.rounded(x, y, a, b, r, color, alpha, border, thick)
    r = math.min(r, a/2, b/2)
    local k = r*0.45
    shape(x, y, string.format(
        'm %.1f 0 l %.1f 0 b %.1f 0 %.1f %.1f %.1f %.1f l %.1f %.1f b %.1f %.1f %.1f %.1f %.1f %.1f l %.1f %.1f b %.1f %.1f 0 %.1f 0 %.1f l 0 %.1f b 0 %.1f %.1f 0 %.1f 0',
        r, a-r, a-k, a, k, a, r, a, b-r, a, b-k, a-k, b, a-r, b, r, b, k, b, b-k, b-r, r, k, k, r), color, alpha, border, thick)
end
function D.rect(x, y, a, b, color, alpha)
    shape(x, y, string.format('m 0 0 l %.3f 0 %.3f %.3f 0 %.3f', a, a, b, b), color, alpha)
end
function D.label(x, y, text, size, color, align, font)
    put(string.format('{\\an%d\\pos(%.1f,%.1f)\\fn%s\\fs%d\\bord0\\shad0\\1c&H%s&\\q2}%s', align or 5, x, y,
        font or T.BOLD, size or 18, bgr(color or T.C.fg), B.clean(text)))
end
function D.glyph(x, y, code, size, color, align) D.label(x, y, code, size or 21, color, align, T.ICONS) end
-- Una parte en negrita y otra normal en la misma línea
function D.pair(x, y, first, size, second, small, color, dim)
    put(string.format('{\\an4\\pos(%.1f,%.1f)\\fn%s\\fs%d\\bord0\\shad0\\1c&H%s&\\q2}%s{\\fn%s\\fs%d\\1c&H%s&}%s', x, y, T.BOLD, size,
        bgr(color), B.clean(first), T.TEXT, small, bgr(dim), B.clean(second)))
end
return D
