-- The line to write to the others. While it is open the keyboard is only for the text.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local room = require 'room'
local speech = require 'speech'
local G, t = T.G, B.t
local M = {on=false}
local SECTION, OPENING, LIMIT = 'candy-typing', 'candy-talk', 300
local chars, at, first = {}, 0, 1
local box

-- If the episode changes, the next player goes on with what was being written.
local function changed()
    S.draft = M.on and #chars > 0 and table.concat(chars) or nil
    S.dirty = true
end
local function insert(text)
    -- A copied text can have several lines, and the ones that don't fit are not worth reading.
    for _, c in ipairs(B.chars((text:sub(1, 4*LIMIT+8):gsub('%c+', ' ')))) do
        local lead = c:byte()
        local whole = #c == (lead < 128 and 1 or lead < 224 and 2 or lead < 240 and 3 or 4)
        if whole and #chars < LIMIT then
            at = at+1
            table.insert(chars, at, c)
        end
    end
    changed()
end
local function move(to)
    at = math.max(0, math.min(#chars, to))
    changed()
end
local function erase()
    if at == 0 then return end
    table.remove(chars, at)
    move(at-1)
end
local function erase_word()
    while at > 0 and chars[at] == ' ' do erase() end
    while at > 0 and chars[at] ~= ' ' do erase() end
end
function M.close(keep)
    if not M.on then return end
    M.on = false
    mp.input_disable_section(SECTION)
    if not keep then chars, at, first = {}, 0, 1 end
    changed()
end
local function submit()
    local text = table.concat(chars):gsub('^%s+', ''):gsub('%s+$', '')
    if text == '' or room.say(text) then M.close() end
end
local function click()
    local screen = require 'screen'
    screen.pointer()
    if not box or not W.over(box.x, box.y, box.w, box.h) then M.close(true) end
end

-- `others` are the keys that still work while typing.
function M.bind(key, open, others)
    local keys = {ENTER=submit, KP_ENTER=submit, ESC=function() M.close() end, BS=erase, ['Shift+BS']=erase, ['Ctrl+BS']=erase_word,
        DEL=function() if chars[at+1] then table.remove(chars, at+1); changed() end end,
        LEFT=function() move(at-1) end, RIGHT=function() move(at+1) end, HOME=function() move(0) end, END=function() move(#chars) end,
        ['Ctrl+v']=function() insert(mp.get_property('clipboard/text') or '') end,
        MBTN_LEFT=click, CLOSE_WIN=S.quit}
    keys['Shift+INS'] = keys['Ctrl+v']
    -- These don't arrive as text.
    local pad = {KP_ADD='+', KP_SUBTRACT='-', KP_MULTIPLY='*', KP_DIVIDE='/', KP_DEC=t('decimal'), ['Shift+SPACE']=' '}
    for i = 0, 9 do pad['KP'..i] = tostring(i) end
    for key, text in pairs(pad) do keys[key] = function() insert(text) end end
    for name, fn in pairs(others) do keys[name] = fn end
    local script = mp.get_script_name()
    local lines = {'ANY_UNICODE script-binding '..script..'/candy-typed'}
    for key, fn in pairs(keys) do
        mp.add_key_binding(nil, 'candy-typing-'..key, function()
            fn()
            require('screen').draw()
        end, {repeatable=true})
        lines[#lines+1] = key..' script-binding '..script..'/candy-typing-'..key
    end
    mp.add_key_binding(nil, 'candy-typed', function(e)
        if not M.on or e.event == 'up' or not e.key_text then return end
        insert(e.key_text)
        require('screen').draw()
    end, {repeatable=true, complex=true})
    mp.input_define_section(SECTION, table.concat(lines, '\n'), 'force')
    if not key or key == '' then return end
    -- mpv takes the keyboard by itself. Waiting for this script would turn a fast first letter into a shortcut.
    mp.add_key_binding(nil, 'candy-chat', function()
        open()
        if not M.on then mp.input_disable_section(SECTION) end
    end)
    mp.input_define_section(OPENING, key..' enable-section '..SECTION..' exclusive; script-binding '..script..'/candy-chat', 'force')
    mp.input_enable_section(OPENING)
end
function M.open()
    if not room.on or M.on then return end
    M.on, S.focus = true, nil
    -- Nothing below receives a key: a space writes a space and doesn't pause for everybody.
    mp.input_enable_section(SECTION, 'exclusive')
    speech.tell(t('room.write'))
    changed()
end
-- The text that was being written in the previous player.
function M.resume(text)
    insert(text)
    M.open()
end

local SIZE = 18
local function width(from, to)
    return to < from and 0 or D.advance(table.concat(chars, '', from, to), SIZE, T.TEXT)
end
local laid
-- Keep the cursor in view when the text is longer than the line.
local function lay(space)
    local key = table.concat({at, space, table.concat(chars)}, ' ')
    if laid and laid.key == key then return laid end
    if at < first then first = math.max(1, at) end
    local low, high = first, at+1
    while low < high do
        local mid = math.floor((low+high)/2)
        if width(mid, at) <= space then high = mid else low = mid+1 end
    end
    first = low
    if width(1, #chars) <= space then first = 1 end
    laid = {key=key, text=table.concat(chars, '', first), cursor=width(first, at)}
    return laid
end
function M.draw()
    if not M.on then return end
    local C = T.C
    local a = math.min(720, D.w-32)
    local x, y, b = (D.w-a)/2, D.h-(S.floating and 54 or 66), 44
    box = {x=x, y=y, w=a, h=b}
    W.sheet(x, y, a, b)
    D.glyph(x+16, y+b/2, G.message, 19, C.accent, 4)
    local left, right = x+46, x+a-16
    if #chars >= LIMIT-50 then
        D.label(right, y+b/2-1, #chars..' / '..LIMIT, 14, #chars == LIMIT and C.accent or C.dim, 6, T.TEXT)
        right = right-74
    elseif a > 560 then
        local help = t('room.typing', {send=B.keyname('ENTER'), close=B.keyname('ESC')})
        D.label(right, y+b/2-1, help, 14, C.dim, 6, T.TEXT)
        right = right-D.advance(help, 14, T.TEXT)-16
    end
    if #chars == 0 then D.label(left+4, y+b/2-1, t('room.hint'), SIZE, C.dim, 4, T.TEXT) end
    local line = lay(math.floor(right-left-4))
    D.clip = string.format('{\\clip(%d,%d,%d,%d)}', math.floor(left-2), math.floor(y), math.ceil(right), math.ceil(y+b))
    D.label(left, y+b/2-1, line.text, SIZE, C.fg, 4, T.TEXT)
    D.clip = nil
    D.rect(left+line.cursor, y+11, 1.5, 22, C.accent)
end
room.finally(function()
    local writing = M.on
    M.close()
    mp.input_disable_section(OPENING)
    if not writing then return end
    -- Nobody stops typing at once, and the next letters would be shortcuts.
    mp.input_enable_section(SECTION, 'exclusive')
    mp.add_timeout(2, function() mp.input_disable_section(SECTION) end)
end)
return M
