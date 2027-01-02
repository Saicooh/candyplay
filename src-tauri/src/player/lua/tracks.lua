-- Keep track selection in sync with the preview in src/lib/tracks.ts.
local B = require 'base'
local has = B.has
local T = {}

local ISO = {ja='jpn',es='spa',en='eng',pt='por',fr='fra',fre='fra',de='deu',ger='deu',it='ita',ko='kor',zh='zho',chi='zho'}
T.NAMES = {jpn=B.t('languages.jpn'), spa=B.t('languages.spa'), eng=B.t('languages.eng'), por=B.t('languages.por'), fra=B.t('languages.fra'),
    deu=B.t('languages.deu'), ita=B.t('languages.ita'), kor=B.t('languages.kor'), zho=B.t('languages.zho')}
T.IN_SENTENCE = {jpn=B.t('languagesInSentence.jpn'), spa=B.t('languagesInSentence.spa'), eng=B.t('languagesInSentence.eng'),
    por=B.t('languagesInSentence.por'), fra=B.t('languagesInSentence.fra'), deu=B.t('languagesInSentence.deu'),
    ita=B.t('languagesInSentence.ita'), kor=B.t('languagesInSentence.kor'), zho=B.t('languagesInSentence.zho')}
local SIGNS = {'sign','song','cartel','letrero','cancion','canción','forzad','forced','karaoke'}
local FULL = {'full','complet','dialog'}
-- Lua's lower() only folds ASCII in UTF-8 titles.
local function normalized(title)
    return (title:lower():gsub('Á','a'):gsub('á','a'):gsub('Ó','o'):gsub('ó','o'):gsub('Ñ','ñ'))
end
T.PROP = {audio='aid', sub='sid'}

-- mpv does not infer the language of explicitly appended sidecar files.
local file_codes = {jp='jpn',latam='es-419',latino='es-419',spanish='spa',english='eng',japanese='jpn',
    castellano='es-es',['español']='spa'}
local function code(t)
    if not t.external or t.type~='sub' or (t.lang and t.lang~='' and t.lang~='und') then return t.lang or '' end
    local file = B.filename(t['external-filename'] or t.title or ''):lower():gsub('%.%w+$','')
    local tokens = {}
    for token in file:gmatch('[^%s%._%-%[%]%(%)]+') do tokens[#tokens+1] = token end
    for i=#tokens,1,-1 do
        local word = tokens[i]
        if file_codes[word] then return file_codes[word] end
        if ISO[word] or T.NAMES[word] then
            local suffix = tokens[i+1]
            if suffix and (suffix=='419' or suffix=='mx' or suffix=='la' or suffix=='br') then return word..'-'..suffix end
            return word
        end
        if not B.contains({'419','la','mx','br','full','forced','signs','songs','sdh','cc','default'},word) then break end
    end
    return t.lang or ''
end
function T.language(t)
    local l = code(t):lower():match('^[^-_]*')
    return ISO[l] or l
end
function T.signs(t)
    local title = normalized(t.title or '')
    return t.forced == true or (not has(title, FULL) and has(title, SIGNS))
end
function T.region(t)
    local suffix = code(t):lower():match('^[^-_]*[-_]([^-_]+)')
    if T.language(t) == 'spa' then
        local title = normalized(t.title or '')
        if suffix == '419' or suffix == 'la' or suffix == 'mx' or title:find('latin') then return '419' end
        if suffix == 'es' or has(title, {'castellano','españa'}) then return 'es' end
    end
    return suffix
end
function T.list(kind)
    local list = {}
    for _, t in ipairs(mp.get_property_native('track-list', {})) do
        if t.type == kind then list[#list+1] = t end
    end
    return list
end
function T.selected(kind)
    for _, t in ipairs(T.list(kind)) do
        if t.selected and (kind ~= 'sub' or tostring(t.id) ~= mp.get_property('secondary-sid')) then return t end
    end
end
function T.information()
    local list = {}
    for _, kind in ipairs({'audio', 'sub'}) do
        for _, t in ipairs(T.list(kind)) do
            list[#list+1] = {type=kind, id=t.id, lang=code(t), title=t.title or '', codec=t.codec or '',
                default=t.default or false, forced=t.forced or false, external=t.external or false,
                channels=t['demux-channel-count'] or 0}
        end
    end
    return {tracks=list, duration=mp.get_property_number('duration', 0),
        width=mp.get_property_number('width', 0), height=mp.get_property_number('height', 0),
        fps=mp.get_property_number('container-fps', 0)}
end
function T.label(t)
    local l = T.language(t)
    local title = t.title or ''
    local base = T.NAMES[l] or l:upper()
    if l == 'spa' and T.region(t) == '419' then
        base = B.t('languages.spaLatin')
    end
    if t.type == 'sub' and T.signs(t) then
        return base == '' and B.t('tracks.signs') or base..' ('..B.t('tracks.signs')..')'
    end
    if t.type == 'sub' and has(normalized(title), FULL) then return (B.t('tracks.full', {language=base}):gsub('^ ', '')) end
    if title:lower():find('latin') then title = '' end
    if base == '' then return title ~= '' and title or B.t('tracks.number', {n=t.id}) end
    if title == '' or title:lower() == base:lower() then return base end
    return base..' ('..title..')'
end
function T.ambiguous()
    local current = T.selected('sub')
    if not current then return {} end
    local list = {}
    for _, t in ipairs(T.list('sub')) do
        if T.language(t) == T.language(current) and not t.forced and ((t.title or '') == '' or t.external) and not T.signs(t) then
            list[#list+1] = t
        end
    end
    return #list > 1 and list or {}
end
function T.select(kind, saved, preferred)
    if (saved and saved.off) or (not saved and preferred == 'no') then
        mp.set_property(T.PROP[kind], 'no')
        return true
    end
    if not saved and preferred == 'auto' then return true end
    local best, score = nil, -1
    for _, t in ipairs(T.list(kind)) do
        local l, title = T.language(t), t.title or ''
        local rank = 0
        if l == preferred then rank = 30 end
        if t.default then rank = rank+1 end
        if has(title:lower(), {'comment', 'comentario'}) then rank = rank-12 end
        if kind == 'sub' and T.signs(t) == (saved and saved.signs or false) then rank = rank+64 end
        if saved and l == saved.lang then
            rank = rank+120
            if saved.region and saved.region == T.region(t) then rank = rank+32 end
            if saved.title == title then rank = rank+20 end
            if saved.id == t.id then rank = rank+2 end
        end
        if (l == preferred or (saved and l == saved.lang)) and rank > score then best = t; score = rank end
    end
    if best and score >= 30 then
        mp.set_property(T.PROP[kind], tostring(best.id))
        return kind == 'audio' or not T.signs(best) or (saved and saved.signs), best
    end
    return false
end
return T
