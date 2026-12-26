-- Pistas de audio y subtítulos. src/lib/tracks.ts repite este criterio para anticiparlas en la ficha.
local B = require 'base'
local has = B.has
local T = {}

local ISO = {ja='jpn',es='spa',en='eng',pt='por',fr='fra',fre='fra',de='deu',ger='deu',it='ita',ko='kor',zh='zho',chi='zho'}
T.NAMES = {jpn=B.t('languages.jpn'), spa=B.t('languages.spa'), eng=B.t('languages.eng'), por=B.t('languages.por'), fra=B.t('languages.fra'),
    deu=B.t('languages.deu'), ita=B.t('languages.ita'), kor=B.t('languages.kor'), zho=B.t('languages.zho')}
-- Como se escriben dentro de una frase
T.IN_SENTENCE = {jpn=B.t('languagesInSentence.jpn'), spa=B.t('languagesInSentence.spa'), eng=B.t('languagesInSentence.eng'),
    por=B.t('languagesInSentence.por'), fra=B.t('languagesInSentence.fra'), deu=B.t('languagesInSentence.deu'),
    ita=B.t('languagesInSentence.ita'), kor=B.t('languagesInSentence.kor'), zho=B.t('languagesInSentence.zho')}
local SIGNS = {'sign','song','cartel','letrero','cancion','canción','forzad','forced','karaoke'}
T.PROP = {audio='aid', sub='sid'}

function T.language(t)
    local l = (t.lang or ''):lower():match('^[^-_]*')
    return ISO[l] or l
end
function T.signs(t)
    return t.forced == true or has((t.title or ''):lower(), SIGNS)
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
        if t.selected then return t end
    end
end
-- Lo que la aplicación guarda para mostrar las pistas sin abrir el vídeo
function T.information()
    local list = {}
    for _, kind in ipairs({'audio', 'sub'}) do
        for _, t in ipairs(T.list(kind)) do
            list[#list+1] = {type=kind, id=t.id, lang=t.lang or '', title=t.title or '', codec=t.codec or '',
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
    local region, title = (t.lang or ''):lower(), t.title or ''
    local base = T.NAMES[l] or l:upper()
    if l == 'spa' and (has(region, {'419', 'la', 'mx'}) or title:lower():find('latin')) then
        base = B.t('languages.spaLatin')
    end
    if t.type == 'sub' and T.signs(t) then
        return (base == '' and '' or base..' · ')..B.t('tracks.signs')
    end
    if title:lower():find('latin') then title = '' end
    if t.type == 'sub' and has(title:lower(), {'full', 'complet', 'dialog', 'diálogo'}) then return (B.t('tracks.full', {language=base}):gsub('^ ', '')) end
    if base == '' then return title ~= '' and title or B.t('tracks.number', {n=t.id}) end
    if title == '' or title:lower() == base:lower() then return base end
    return base..' · '..title
end
-- Dos subtítulos del mismo idioma sin nada que los distinga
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
-- Activa la pista guardada o la del idioma preferido. Devuelve si sirve para seguir los diálogos.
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
        if kind == 'sub' and T.signs(t) == (saved and saved.signs or false) then rank = rank+8 end
        if saved and l == saved.lang then
            rank = rank+60
            if saved.title == title then rank = rank+20 end
            if saved.id == t.id then rank = rank+2 end
        end
        if rank > score then best = t; score = rank end
    end
    if best and score >= 30 then
        mp.set_property(T.PROP[kind], tostring(best.id))
        return kind == 'audio' or not T.signs(best) or (saved and saved.signs)
    end
    return false
end
return T
