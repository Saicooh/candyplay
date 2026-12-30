-- How the other people look on top of the video. Names, colors and messages come from them.
local B = require 'base'
local T = require 'theme'
local D = require 'draw'
local M = {}

local function light(hex)
    local sum = 0
    for i, part in ipairs({0.2126, 0.7152, 0.0722}) do sum = sum+part*(tonumber(hex:sub(i*2-1, i*2), 16)/255)^2.2 end
    return sum
end
-- Anyone can choose a color, and it has to be readable on this background.
local tones = {}
function M.tone(color, back)
    local key = tostring(color)..back
    if not tones[key] then
        local hex, base = tostring(color):match('^#?(%x%x%x%x%x%x)$') or '9AA0B5', light(back)
        for i = 0, 10 do
            tones[key] = T.mix(hex, base > 0.3 and '000000' or 'FFFFFF', i/10)
            local a, b = light(tones[key]), base
            if (math.max(a, b)+0.05)/(math.min(a, b)+0.05) >= 4 then break end
        end
    end
    return tones[key]
end
local function initial(name)
    local c = B.chars(B.clean(name))[1] or '?'
    -- Lua only knows the capital letters of ASCII.
    return #c == 2 and c:byte() == 195 and c:byte(2) >= 160 and c:byte(2) ~= 183 and '\195'..string.char(c:byte(2)-32) or c:upper()
end
-- The photos go over the interface, which can't draw them. Each one takes a slot while it is in sight,
-- and mpv has none after 63.
local FIRST, SLOTS, SIDE = 39, 24, 96
local files, shown, wanted = {}, {}, {}
function M.photo(id, file) files[id] = file end
function M.start() wanted = {} end
function M.place()
    for i = 1, SLOTS do
        local p = wanted[i]
        local key = p and table.concat(p, ':')
        if key ~= shown[i] then
            shown[i] = key
            if p then mp.commandv('overlay-add', FIRST+i, p[1], p[2], p[3], p[4], 'bgra', SIDE, p[5], SIDE*4, p[6], p[7])
            else mp.commandv('overlay-remove', FIRST+i) end
        end
    end
end
local function photo(x, y, size, file)
    local wide = math.floor(size*D.scale+0.5)
    if #wanted == SLOTS or wide < 8 or (D.opacity or 1) < 0.6 then return end
    local left, top = math.floor((x-size/2)*D.scale+0.5), math.floor((y-size/2)*D.scale+0.5)
    local first, last = 0, SIDE
    -- Lists cut what goes past their edges.
    local high, low = (D.clip or ''):match('clip%(%-?%d+,(%-?%d+),%-?%d+,(%-?%d+)%)')
    if high then
        first = math.max(0, math.ceil((high*D.scale-top)/wide*SIDE))
        last = math.min(SIDE, math.floor((low*D.scale-top)/wide*SIDE))
    end
    local rows = last-first
    local tall = math.floor(rows*wide/SIDE+0.5)
    if rows < 1 or tall < 1 then return end
    wanted[#wanted+1] = {left, top+math.floor(first*wide/SIDE+0.5), file, first*SIDE*4, rows, wide, tall}
end
function M.face(x, y, size, person, off)
    local color = (tostring(person.color):match('^#?(%x%x%x%x%x%x)$') or '9AA0B5'):upper()
    if off then color = T.mix(color, T.C.panel, 0.65) end
    local ink = off and T.C.dim or light(color) > 0.3 and '17121A' or 'FFFFFF'
    local file = not off and person.photo and files[person.photo]
    -- A little smaller under a photo, so that no color shows around it.
    local disc = file and size-2 or size
    D.rounded(x-disc/2, y-disc/2, disc, disc, disc/2, color)
    D.label(x, y-1, initial(person.name), math.floor(size*0.56), ink)
    if file then photo(x, y, size, file) end
end
function M.off(p) return not p.here or p.player == 'away' end

-- Split a message into the lines that fit, as libass measures them.
function M.wrap(text, size, wide, limit)
    local chars, lines, from = B.chars(B.clean(text)), {}, 1
    local function fits(to, tail)
        return D.advance(table.concat(chars, '', from, to)..(tail or ''), size, T.TEXT) <= wide
    end
    while from <= #chars and #lines < limit do
        local last = #lines == limit-1
        local low, high = from, math.min(#chars, from+120)
        while low < high do
            local mid = math.ceil((low+high)/2)
            if fits(mid) then low = mid else high = mid-1 end
        end
        local to = low
        if to < #chars and last then
            while to > from and not fits(to, '…') do to = to-1 end
        elseif to < #chars then
            for i = to+1, from+1, -1 do if chars[i] == ' ' then to = i-1; break end end
        end
        lines[#lines+1] = (table.concat(chars, '', from, to):gsub('%s+$', ''))..(last and to < #chars and '…' or '')
        from = to+1
        while chars[from] == ' ' do from = from+1 end
    end
    return lines
end
return M
