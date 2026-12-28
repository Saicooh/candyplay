-- Paneles laterales.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local A = require 'actions'
local tracks = require 'tracks'
local image = require 'image'
local lossless = require 'lossless'
local fps = require 'fps'
local tune = require 'tune'
local scaler = require 'scaler'
local episode = require 'episode'
local window = require 'window'
local speech = require 'speech'
local lines = require 'panel_lines'
local G, cfg = T.G, B.cfg
local M, panels = {}, {}
local t = B.t

function M.close()
    if S.panel == 'smooth' then image.stop_compare() elseif S.panel == 'lines' then lines.stop() end
    S.panel, S.scroll, S.rows, S.sure = nil, 0, nil, nil
    S.focus, S.follow, S.parent, S.keyboard = nil, nil, nil, nil
    S.dirty = true
end
local TITLES = {tracks=t('titles.tracks'), doubt=t('tracks.subtitles'), more=t('titles.more'), speed=t('titles.speed'), smooth=t('titles.smooth'),
    diagnosis=t('titles.diagnosis'), help=t('titles.help'), list=t('titles.list'), marks=t('titles.marks'), lines=t('titles.lines'),
    scale=t('titles.scale'), tune=t('titles.tune'), lsfg='Lossless Scaling'}
function M.open(name)
    local same, keyboard = S.panel == name, S.focus ~= nil
    M.close()
    if not same then
        S.keyboard = keyboard -- Para devolver el foco al botón de la barra
        S.opened_at = B.now()
        S.panel = name
        if name == 'lines' then lines.start() elseif name == 'smooth' then image.open_compare() end
        speech.tell(TITLES[name])
    end
    S.wake()
end
-- Volver al menú conserva la posición, incluso si la opción estaba al final de la lista.
local function submenu(name)
    return function()
        local parent, scroll, focus, up = S.panel, S.scroll, S.focus, S.parent
        M.open(name)
        S.parent = function()
            M.open(parent)
            S.scroll, S.focus, S.parent = scroll, focus, up
        end
    end
end
M.submenu = submenu
function M.compare()
    if not S.compare then M.close(); image.open_compare() end
end
function M.draw() panels[S.panel]() end
local function list(a, rows, foot, top) W.list(a, TITLES[S.panel], rows, M.close, foot, top) end
M.list = list

local function sync_rows(rows)
    if mp.get_property('sid') == 'no' then return end
    rows[#rows+1] = W.divider
    rows[#rows+1] = W.stepper('panel:sync', t('sync.name'), B.seconds(S.delay), function(d) A.delay(S.delay+d*0.1) end)
    local group = B.session.group
    if S.new_delay and not S.new_delay.shared and group ~= '' then
        -- Afecta a otros episodios, así que se confirma con una segunda pulsación
        rows[#rows+1] = W.row('panel:shared', t(S.sure and 'sync.confirm' or 'sync.share', {group=group}), function()
            if S.sure then A.delay(S.delay, true); S.say(t('sync.shared', {group=group}), 2.5) end
            S.sure, S.rows = not S.sure, nil
        end, {icon=G.check, note=t('sync.note'), h=50})
    end
end
function panels.tracks()
    local rows = {W.section(t('tracks.audio'), G.volume)}
    for _, track in ipairs(tracks.list('audio')) do
        rows[#rows+1] = W.row('panel:a'..track.id, tracks.label(track), function() A.pick(track) end, {on=track.selected})
    end
    if #rows == 1 then rows[2] = W.fact(t('tracks.noAudio'), '') end
    rows[#rows+1] = W.divider
    rows[#rows+1] = W.section(t('tracks.subtitles'), G.cc)
    local doubts = {}
    for i, track in ipairs(tracks.ambiguous()) do doubts[track.id] = i end
    for _, track in ipairs(tracks.list('sub')) do
        local text = tracks.label(track)
        if doubts[track.id] and (track.title or '') == '' then text = text..' · '..t('tracks.number', {n=doubts[track.id]}) end
        rows[#rows+1] = W.row('panel:s'..track.id, text, function() A.pick(track) end, {on=track.selected})
    end
    rows[#rows+1] = W.row('panel:off', t('tracks.off'), A.subs_off, {on=mp.get_property('sid') == 'no'})
    if next(doubts) then
        rows[#rows+1] = W.row('panel:doubt', t('tracks.try'), submenu('doubt'), {icon=G.help, arrow=true})
    end
    rows[#rows+1] = W.row('panel:add', t('tracks.add'), A.add_subtitle, {icon=G.add})
    sync_rows(rows)
    list(356, rows, function(x, y, a)
        W.checkbox('panel:remember', x+18, y, a-40, t('actions.remember'), S.remember, A.toggle_remember)
    end)
end
function panels.doubt()
    local found = tracks.ambiguous()
    if #found == 0 then M.open('tracks'); return end
    local rows, current = {}, 1
    local language = tracks.language(found[1])
    for i, track in ipairs(found) do
        if track.selected then current = i end
        local detail = track.external and B.filename(track['external-filename'] or track.title or '')
            or (track.codec or '')..' · '..t('doubt.number', {n=track.id})
        rows[i] = W.row('panel:try'..i, (tracks.NAMES[language] or t('tracks.subtitles'))..'  ·  '..t('tracks.number', {n=i}), function()
            mp.set_property('sid', tostring(track.id))
        end, {note=t(track.selected and 'doubt.trying' or 'doubt.try')..'  ·  '..detail, h=50, icon=track.selected and G.cc or G.play, on=track.selected})
    end
    -- En ventanas muy bajas el sitio es para las pistas
    local top = D.h > 420 and {h=48, draw=function(x, y)
        D.label(x+24, y+14, t('doubt.text', {n=#found, language=tracks.IN_SENTENCE[language] or t('doubt.sameLanguage')}), 16, T.C.dim, 4, T.TEXT)
        D.label(x+24, y+36, t('doubt.hint'), 16, T.C.dim, 4, T.TEXT)
    end} or nil
    list(384, rows, function(x, y, a)
        W.checkbox('panel:remember', x+18, y, 176, t('doubt.series'), S.remember, A.toggle_remember)
        W.button('panel:use', x+a-154, y-18, 130, 36, t('doubt.use', {n=current}),
            function() A.pick(found[current]); M.close() end,
            {size=16, fill=T.C.solid, color=T.C.solid_fg, icon=G.check, width=106})
    end, top)
end
-- Las seis velocidades caben incluso si la ventana mide 360 px de alto.
function panels.speed()
    local x, y, width, C = D.w-344, 26, 316, T.C
    W.box(x, y, width, 160)
    W.header(x, y, width, TITLES.speed, M.close)
    for i, value in ipairs({0.75, 1, 1.25, 1.5, 1.75, 2}) do
        local on = S.speed == value
        local text = B.rate(value)
        W.button('panel:rate'..i, x+20+94*((i-1)%3), y+60+44*math.floor((i-1)/3), 88, 36, text, function()
            M.close()
            A.speed(value)
        end, {fill=on and C.accent or C.soft, color=on and C.on or C.fg, name=on and t('speed.selected', {rate=text}) or text})
        W.hits[#W.hits].order = i
    end
end
function panels.more()
    local rows = {}
    local function add(id, icon, text, fn)
        local nested = type(fn) == 'string'
        local action = nested and submenu(fn) or function() M.close(); fn() end
        rows[#rows+1] = W.row('panel:'..id, text, action, {h=42, icon=icon, arrow=nested})
    end
    if episode.upcoming() then add('next', G.next, t('actions.next'), episode.next) end
    if #S.queue > 0 or #(cfg.episodes or {}) > 1 then add('list', G.list, t('more.list'), 'list') end
    add('speed', G.speed, TITLES.speed..'  ·  '..B.rate(S.speed), 'speed')
    add('full', G.full, t(S.fullscreen and 'actions.exitFullScreen' or 'actions.fullScreen'), window.fullscreen)
    add('float', G.float, t('actions.float'), window.float)
    if cfg.discord and not cfg.private then
        rows[#rows+1] = W.row('panel:discord', t('more.discord'), function()
            S.hideDiscord = not S.hideDiscord
            S.save()
            S.say(t(S.hideDiscord and 'more.discordOff' or 'more.discordOn'), 3)
        end, {h=42, icon=G.share, on=not S.hideDiscord, switch=true})
    end
    rows[#rows+1] = W.divider
    add('lines', G.search, TITLES.lines, 'lines')
    add('marks', G.cut, TITLES.marks, 'marks')
    add('shot', G.camera, t('actions.shot'), A.capture)
    rows[#rows+1] = W.divider
    add('image', G.moon, TITLES.smooth..'  ·  '..t(image.on() and 'modes.smooth' or 'modes.original'), 'smooth')
    add('scale', G.scale, TITLES.scale..'  ·  '..scaler.NAMES[scaler.wanted], 'scale')
    rows[#rows+1] = W.row('panel:fps', t('more.fps'), fps.toggle, {h=42, icon=G.screen, on=S.fps, switch=true})
    add('defect', G.flag, t('defect.mark'), A.defect)
    add('diag', G.chart, TITLES.diagnosis, 'diagnosis')
    add('help', G.help, TITLES.help, 'help')
    list(326, rows)
end
function panels.smooth()
    local compare = S.compare
    if not compare then S.panel = nil; return end
    local C = T.C
    local a, x, y = 340, D.w-368, 26
    local on = image.on()
    -- Los modelos de Lossless Scaling se comparan con la misma escena, si caben
    local options = lossless.available and 46 or 0
    local models = lossless.available and D.h > 420 and 46 or 0
    W.box(x, y, a, 262+options+models)
    W.header(x, y, a, TITLES.smooth, M.close)
    D.label(x+24, y+76, t('smooth.compare'), 18, C.fg, 4)
    D.label(x+24, y+101, B.clock(compare.a)..' – '..B.clock(compare.b)..'   ·   '..t('smooth.length', {n=math.floor(compare.b-compare.a+0.5)}), 16, C.dim, 4, T.TEXT)
    W.button('panel:original', x+24, y+122, 142, 38, t('modes.original'), function() image.replay(false) end, {fill=not on and C.accent or C.soft, color=not on and C.on or C.fg})
    W.button('panel:fluid', x+174, y+122, 142, 38, t('modes.smooth'), function() image.replay(true) end,
        {fill=on and C.accent or C.soft, color=on and C.on or C.fg, icon=G.moon, width=76})
    W.button('panel:again', x+24, y+168, 292, 38, t('smooth.again'), function() image.replay() end, {fill=C.soft, icon=G.retry, width=160})
    if models > 0 then
        -- El que se está usando de verdad, que puede no ser el elegido
        local using = lossless.on() and lossless.model()
        for i, choice in ipairs(tune.list('lsfg')[1].choices) do
            local chosen = choice[1] == using
            W.button('panel:model'..i, x+24+99*(i-1), y+214, 94, 38, choice[1] == 'light' and t('smooth.light') or choice[2], function()
                tune.set('lsfg', 'model', choice[1])
                lossless.retune()
                image.replay(true)
                if not lossless.on() then S.say(t('smooth.onlyMpv'), 4) end
            end, {size=15, fill=chosen and C.accent or C.soft, color=chosen and C.on or C.fg, name=chosen and t('states.selected', {name=choice[2]}) or choice[2]})
        end
    end
    if options > 0 then
        W.button('panel:lsfg', x+24, y+214+models, 292, 38, t('smooth.options'), submenu('lsfg'), {fill=C.soft, icon=G.sliders, width=246})
    end
    W.checkbox('panel:remember', x+18, y+232+options+models, a-40, t('actions.remember'), S.remember, A.toggle_remember)
end
function panels.diagnosis()
    local video = tracks.selected('video') or {}
    local none = t('diagnosis.noData')
    local function rate(name, unit)
        local v = mp.get_property_number(name, 0)
        return v > 0 and t(unit, {n=B.decimal('%.3f', v)}) or none
    end
    local function count(name) return tostring(mp.get_property_number(name) or none) end
    local on, sync = image.on(), mp.get_property_bool('display-sync-active', false)
    local hwdec = mp.get_property('hwdec-current') or 'no'
    local rows = {
        W.fact(t('diagnosis.source'), string.format('%d × %d · %s', mp.get_property_number('width', 0), mp.get_property_number('height', 0), video.codec or none)),
        W.fact(t('diagnosis.videoRate'), rate('container-fps', 'units.fps')),
        W.fact(t('diagnosis.displayRate'), rate('display-fps', 'units.hertz')),
        W.fact(t('diagnosis.decoding'), hwdec ~= 'no' and 'GPU · '..hwdec or 'CPU'),
        W.divider,
        W.fact(t('diagnosis.wanted'), t(image.wanted and 'modes.smooth' or 'modes.original')),
        W.fact(t('diagnosis.active'), on and t('modes.smooth')..' · '..(not sync and t('diagnosis.waiting') or lossless.on() and lossless.name() or 'mpv')
            or t('modes.original')),
        W.fact(t('diagnosis.sync'), t(sync and 'diagnosis.syncOn' or 'diagnosis.syncOff')),
        W.fact(TITLES.scale, scaler.NAMES[scaler.wanted]..(scaler.active() ~= scaler.wanted and ' · '..t('diagnosis.noEffect') or '')),
        W.fact(t('diagnosis.cost'), t('units.milliseconds', {n=B.decimal('%.1f', scaler.cost())})..(lossless.on() and ' + Lossless Scaling' or '')),
        W.divider,
        W.fact(t('diagnosis.dropped'), count('frame-drop-count')),
        W.fact(t('diagnosis.undecoded'), count('decoder-frame-drop-count')),
        W.fact(t('diagnosis.mistimed'), count('mistimed-frame-count')),
        W.fact(t('diagnosis.distinct'), lossless.on() and lossless.rate and string.format('%.0f', lossless.rate) or t('diagnosis.unmeasured')),
    }
    if B.session.remote then
        rows[#rows+1] = W.divider
        rows[#rows+1] = W.fact(t('diagnosis.ahead'), t('units.seconds', {n=math.floor(mp.get_property_number('demuxer-cache-duration', 0))}))
    end
    for i, row in ipairs(rows) do
        if row ~= W.divider then row.id = 'panel:metric'..i end
    end
    list(410, rows)
end
function panels.help()
    if not S.rows then
        S.rows = {}
        for i, item in ipairs(cfg.help or {}) do S.rows[i] = W.fact(item[2], B.keyname(cfg.keys[item[1]]), 'panel:h'..i) end
        S.rows[#S.rows+1] = W.divider
        for i, item in ipairs({{t('help.walk'), B.keyname('TAB')}, {TITLES.more, t('help.rightClick')}, {t('help.back'), B.keyname('ESC')}}) do
            S.rows[#S.rows+1] = W.fact(item[1], item[2], 'panel:hh'..i)
        end
    end
    list(410, S.rows)
end
-- Los paneles más largos tienen su propio archivo
for name, draw in pairs({marks=require 'panel_marks', list=require 'panel_list', scale=require 'panel_scale', lines=lines.draw,
    tune=require 'panel_tune'.scaler, lsfg=require 'panel_tune'.lossless}) do
    panels[name] = function() draw(M) end
end
return M
