-- Frases de los subtítulos, para buscarlas o repetirlas. Un segundo mpv saca el texto de toda la pista si el
-- archivo está en este equipo. Si no, se van anotando las que pasan.
local B = require 'base'
local S = require 'state'
local T = require 'tracks'
local M = {}
local LEAD = 1 -- Se vuelve un poco antes de la frase
local FORMAT = {ass='ass', ssa='ass', subrip='srt', webvtt='vtt'}
-- Los carteles y las canciones no son diálogo
local STYLES = {'sign', 'cartel', 'letrero', 'song', 'karaoke', 'romaji', 'kanji', 'title'}

local full, heard = {}, {}

local function clean(text)
    text = text:gsub('{[^}]*}', ''):gsub('<[^>]*>', ''):gsub('\\[Nnh]', ' '):gsub('%s+', ' ')
    return (text:gsub('^ ', ''):gsub(' $', ''))
end
local function seconds(h, m, s, f) return h*3600+m*60+s+tonumber('0.'..f) end
local STAMP = '(%d+):(%d+):(%d+)[.,](%d+)'
local function parse_ass(text, add)
    for line in text:gmatch('[^\r\n]+') do
        local h, m, s, f, h2, m2, s2, f2, style, rest =
            line:match('^Dialogue: [^,]*,'..STAMP..','..STAMP..',([^,]*),(.*)$')
        if h and not B.has(style:lower(), STYLES) then
            -- Quedan el nombre, tres márgenes y el efecto antes del texto
            local effect, body = rest:match('^[^,]*,[^,]*,[^,]*,[^,]*,([^,]*),(.*)$')
            if body and effect == '' and not body:find('\\p[1-9]') then
                add(seconds(h, m, s, f), seconds(h2, m2, s2, f2), body)
            end
        end
    end
end
local function parse_srt(text, add)
    text = text:gsub('\r', '')..'\n\n'
    for h, m, s, f, h2, m2, s2, f2, body in text:gmatch(STAMP..' %-%-> '..STAMP..'[^\n]*\n(.-)\n\n') do
        add(seconds(h, m, s, f), seconds(h2, m2, s2, f2), body)
    end
end
-- Lista ordenada y sin las copias que algunos grupos ponen para dibujar sombras
local function read(name, format, offset)
    local file = io.open(name, 'rb')
    if not file then return end
    local list = {}
    local parse = format == 'ass' and parse_ass or parse_srt
    parse(file:read('*a'), function(from, to, body)
        local text = clean(body)
        if text ~= '' then list[#list+1] = {from=from+offset, to=to+offset, text=text} end
    end)
    file:close()
    table.sort(list, function(a, b) return a.from < b.from end)
    local out = {}
    for _, l in ipairs(list) do
        local last = out[#out]
        if last and last.text == l.text and l.from <= last.to+0.1 then last.to = math.max(last.to, l.to)
        else out[#out+1] = l end
    end
    return out
end

local function track() return T.selected('sub') end
-- Por qué no se puede buscar, si es que no se puede
function M.problem()
    local t = track()
    if not t then return 'Activa unos subtítulos para buscar' end
    if (t.codec or ''):find('pgs') or (t.codec or ''):find('dvd') or (t.codec or ''):find('dvb') then
        return 'Estos subtítulos son imágenes sin texto'
    end
end
-- Lee la pista elegida la primera vez que hace falta
function M.load(done)
    local t = track()
    if not t or full[t.id] or not B.session.mpv then return end
    local format = FORMAT[t.codec]
    if not format or (B.session.remote and not t.external) then return end
    local entry = {loading=true}
    full[t.id] = entry
    local name = 'text-'..t.id
    -- mpv no abre un archivo solo con subtítulos, así que lleva un audio mudo
    local audio, sid = 1, 1
    if not t.external then
        sid = t.id
        for _, a in ipairs(T.list('audio')) do if not a.external then audio = audio+1 end end
    end
    mp.command_native_async({name='subprocess', playback_only=false, capture_stdout=false, capture_stderr=false, args={
        B.session.mpv, '--no-config', '--load-scripts=no', '--no-terminal', '--vo=null', '--ao=null', '--vid=no', '--pause',
        '--audio-files=av://lavfi:anullsrc=r=8000:cl=mono', '--aid='..audio, '--sid='..sid, '--cache=yes',
        '--demuxer-readahead-secs=100000', '--demuxer-max-bytes=64MiB', '--stream-record='..name..'.'..format,
        '--script=candy', '--script-opts=candy-text='..name..'.json', '--', t.external and t['external-filename'] or B.session.path}},
        function()
            entry.loading = nil
            local info = B.read(name..'.json')
            entry.lines = info and read(name..'.'..format, format, info.start)
            S.rows, S.dirty = nil, true
            if done then done() end
        end)
end
function M.loading()
    local t = track()
    return t and full[t.id] and full[t.id].loading or false
end
-- Las frases y cuántas han pasado ya. Las de escenas posteriores no se muestran.
function M.lines()
    local t = track()
    if not t then return {}, 0 end
    local entry = full[t.id]
    if not (entry and entry.lines) then
        local list = heard[t.id] or {}
        return list, #list
    end
    -- Se parte de la última cuenta, que casi nunca cambia
    local list, n = entry.lines, entry.count or 0
    while list[n+1] and M.at(list[n+1]) <= S.furthest do n = n+1 end
    while n > 0 and M.at(list[n]) > S.furthest do n = n-1 end
    entry.count = n
    return list, n
end
function M.at(l) return l.from+S.delay end
function M.go(l) mp.commandv('seek', math.max(0, M.at(l)-LEAD), 'absolute+exact'); S.wake() end
-- Vuelve a la última frase. Si se repite enseguida, a la anterior.
function M.again()
    local problem = M.problem()
    if problem then return S.say(problem, 2.5) end
    local function back()
        local list, n = M.lines()
        while n > 0 and M.at(list[n]) > S.position do n = n-1 end
        if n > 0 then M.go(list[n]) else S.say('Todavía no hay una frase que repetir') end
    end
    M.load(back)
    if not M.loading() then back() end
end
mp.observe_property('sub-text', 'string', function(_, text)
    local t = text and text ~= '' and track()
    local from = t and mp.get_property_number('sub-start')
    if not from then return end
    from = from-S.delay
    local list = heard[t.id] or {}
    heard[t.id] = list
    local at = #list+1
    while at > 1 and list[at-1].from > from+0.05 do at = at-1 end
    local before = list[at-1]
    if before and math.abs(before.from-from) <= 0.05 then return end
    table.insert(list, at, {from=from, text=clean(text)})
end)

-- Búsqueda sin distinguir mayúsculas ni acentos
local PLAIN = {['á']='a', ['é']='e', ['í']='i', ['ó']='o', ['ú']='u', ['ü']='u', ['ñ']='n', ['Á']='a', ['É']='e', ['Í']='i',
    ['Ó']='o', ['Ú']='u', ['Ü']='u', ['Ñ']='n', ['à']='a', ['è']='e', ['ì']='i', ['ò']='o', ['ù']='u', ['ã']='a', ['õ']='o',
    ['â']='a', ['ê']='e', ['ô']='o', ['ç']='c', ['Ç']='c'}
function M.plain(text) return (text:gsub('\195[\128-\191]', PLAIN):lower()) end
function M.find(query)
    local q, out = M.plain(query), {}
    local list, n = M.lines()
    for i = 1, n do
        local l = list[i]
        l.plain = l.plain or M.plain(l.text)
        if l.plain:find(q, 1, true) then out[#out+1] = l end
    end
    return out, #out
end
return M
