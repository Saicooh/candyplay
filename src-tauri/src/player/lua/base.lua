local util = require 'mp.utils'
local B = {util=util, now=mp.get_time}

function B.read(name)
    local f = io.open(name, 'rb')
    if not f then return end
    local data = util.parse_json(f:read('*a') or '')
    f:close()
    return data
end
function B.write(name, data)
    local f = io.open(name, 'wb')
    if f then
        f:write(util.format_json(data))
        f:close()
    end
end
B.session = B.read('session.json')
B.cfg = B.session.opts
-- Standalone scripts can also run without the host process.
function B.notify(name, data)
    if B.session.ipc then
        mp.commandv('script-message', 'candy-'..name, util.format_json(data))
    else
        B.write(name..'.json', data)
    end
end

local texts = B.session.texts or {}
function B.t(key, values)
    local found = texts
    for part in key:gmatch('[^.]+') do found = type(found) == 'table' and found[part] end
    if type(found) == 'table' then found = found[values and values.n == 1 and 'one' or 'other'] or found.other end
    if type(found) ~= 'string' then return key end
    return (found:gsub('{(%w+)}', function(name) return values and values[name] and tostring(values[name]) end))
end
local t = B.t
function B.decimal(format, v) return (string.format(format, v):gsub('%.', t('decimal'))) end
function B.clock(v)
    v = math.max(0, math.floor(v))
    return (v >= 3600 and string.format('%d:', math.floor(v/3600)) or '')
        ..string.format('%02d:%02d', math.floor(v/60)%60, v%60)
end
function B.has(text, words)
    for _, w in ipairs(words) do
        if text:find(w, 1, true) then return true end
    end
    return false
end
function B.contains(list, value)
    for _, v in ipairs(list) do if v == value then return true end end
    return false
end
local CHAR = '[%z\1-\127\194-\244][\128-\191]*'
function B.chars(text)
    local list = {}
    for c in text:gmatch(CHAR) do list[#list+1] = c end
    return list
end
function B.length(text)
    local n = 0
    for _ in text:gmatch(CHAR) do n = n+1 end
    return n
end
function B.clean(text) return (tostring(text):gsub('[{}\\\n\r]', ' ')) end
function B.cut(text, max)
    local count, out = 0, {}
    for c in B.clean(text):gmatch(CHAR) do
        count = count+1
        if count > max then return table.concat(out, '', 1, max-1)..'…' end
        out[count] = c
    end
    return table.concat(out)
end
-- Approximate the width of CJK characters as two units.
function B.fit(text, units)
    local n, out = 0, {}
    for c in B.clean(text):gmatch(CHAR) do
        n = n + ((#c >= 3 and c:byte() >= 0xE3) and 2 or 1)
        if n > units then return table.concat(out)..'…' end
        out[#out+1] = c
    end
    return table.concat(out)
end
-- Open a library file in another mpv with the same limits as the main player.
function B.open(args, path, subtitle)
    for _, option in ipairs(B.session.guard or {}) do args[#args+1] = option end
    -- The limits can let a video continue in another file, but a subtitle never needs one.
    if subtitle then
        args[#args+1] = '--demuxer=lavf'
        args[#args+1] = '--access-references=no'
    end
    args[#args+1] = '--'
    args[#args+1] = path
    return args
end
function B.filename(path) return (path:match('[^/\\]*$')) end
function B.seconds(v) return t('units.seconds', {n=B.decimal('%+.1f', v)}) end
B.min_speed, B.max_speed = 0.5, 2
function B.rate(v) return B.decimal('%g×', v) end

local KEYS = {SPACE=t('keys.space'), LEFT='←', RIGHT='→', UP='↑', DOWN='↓', ESC=t('keys.esc'), ENTER=t('keys.enter'), TAB=t('keys.tab'),
    PGUP=t('keys.pageUp'), PGDWN=t('keys.pageDown'), HOME=t('keys.home'), END=t('keys.end'), INS=t('keys.insert'), DEL=t('keys.delete'),
    BS=t('keys.backspace'), SHARP='#', Shift=t('keys.shift'), Ctrl=t('keys.ctrl')}
function B.keyname(k)
    if not k or k == '' then return t('keys.none') end
    local mods, base = k:match('^(.*%+)([^+]+)$')
    base = base or k
    if #base == 1 and base:lower() ~= base then mods = (mods or '')..'Shift+' end
    return (mods or ''):gsub('%a+', KEYS)..(KEYS[base] or (#base == 1 and base:upper() or base))
end
return B
