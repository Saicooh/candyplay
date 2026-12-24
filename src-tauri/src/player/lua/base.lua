-- Datos de la sesión y utilidades de texto.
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
local CHAR = '[%z\1-\127\194-\244][\128-\191]*'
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
-- Una línea japonesa o coreana ocupa aproximadamente el doble por carácter.
function B.fit(text, units)
    local n, out = 0, {}
    for c in B.clean(text):gmatch(CHAR) do
        n = n + ((#c >= 3 and c:byte() >= 0xE3) and 2 or 1)
        if n > units then return table.concat(out)..'…' end
        out[#out+1] = c
    end
    return table.concat(out)
end
function B.filename(path) return (path:match('[^/\\]*$')) end
function B.seconds(v) return (string.format('%+.1f s', v):gsub('%.', ',')) end
function B.rate(v) return (string.format('%g×', v):gsub('%.', ',')) end

local KEYS = {SPACE='Espacio', LEFT='←', RIGHT='→', UP='↑', DOWN='↓', ESC='Esc', ENTER='Intro', TAB='Tab', PGUP='Re Pág',
    PGDWN='Av Pág', HOME='Inicio', END='Fin', INS='Insert', DEL='Supr', BS='Retroceso', SHARP='#'}
function B.keyname(k)
    if not k or k == '' then return 'Sin tecla' end
    local mods, base = k:match('^(.*%+)([^+]+)$')
    base = base or k
    if #base == 1 and base:lower() ~= base then mods = (mods or '')..'Mayús+' end
    return (mods or ''):gsub('Shift%+', 'Mayús+')..(KEYS[base] or (#base == 1 and base:upper() or base))
end
return B
