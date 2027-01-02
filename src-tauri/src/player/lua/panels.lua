local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local A = require 'actions'
local comfort = require 'comfort'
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
local room = require 'room'
local chat = require 'chat'
local G, cfg = T.G, B.cfg
local M, panels = {}, {}
local t = B.t
local SPEED_SLIDER = 'panel:speed-slider'

local people, photos, shown = nil, {}, {}
local function hide_photos(visible)
    for i in pairs(shown) do
        if not visible[i] then mp.commandv('overlay-remove', 20+i); shown[i] = nil end
    end
end
function M.close()
    hide_photos({})
    if S.drag and S.drag.id == SPEED_SLIDER then S.drag = nil; S.save() end
    if S.panel == 'timer' then comfort.action='pause'; comfort.at_end=true end
    if S.panel == 'smooth' then image.stop_compare() elseif S.panel == 'lines' then lines.stop() end
    S.scroll_view = nil
    S.panel, S.scroll, S.rows, S.sure = nil, 0, nil, nil
    S.focus, S.follow, S.parent, S.keyboard = nil, nil, nil, nil
    S.dirty = true
end
local TITLES = {captures=t('tools.captures'), timer=t('tools.timer'), secondary=t('tools.second'),cast=t('titles.cast'),picture=t('titles.picture'), tracks=t('bar.tracks'), doubt=t('tracks.subtitles'), more=t('titles.more'), speed=t('titles.speed'), smooth=t('titles.smooth'),
    diagnosis=t('titles.diagnosis'), help=t('titles.help'), list=t('titles.list'), marks=t('titles.marks'), lines=t('titles.lines'),
    scale=t('titles.scale'), tune=t('titles.tune'), lsfg='Lossless Scaling', room=t('titles.room')}
function M.open(name)
    -- Dragging the speed slider also focuses it, without using the keyboard.
    local same, keyboard = S.panel == name, S.focus ~= nil and S.focus ~= SPEED_SLIDER
    M.close()
    if not same then
        S.keyboard = keyboard -- Return focus to the toolbar button after Escape.
        S.opened_at = B.now()
        S.panel = name
        if name == 'lines' then lines.start() elseif name == 'smooth' then image.open_compare() end
        speech.tell(TITLES[name])
    end
    S.wake()
end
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
    rows[#rows+1] = W.gap
    rows[#rows+1] = W.stepper('panel:sync', t('sync.name'), B.seconds(S.delay), function(d) A.delay(S.delay+d*0.1) end)
    local group = B.session.group
    if S.new_delay and not S.new_delay.shared and group ~= '' then
        -- Sharing the offset affects other episodes, so require a second press.
        rows[#rows+1] = W.row('panel:shared', t(S.sure and 'sync.confirm' or 'sync.share', {group=group}), function()
            if S.sure then A.delay(S.delay, true); S.say(t('sync.shared', {group=group}), 2.5) end
            S.sure, S.rows = not S.sure, nil
        end, {icon=G.check, note=t('sync.note'), h=50})
    end
end
function panels.tracks()
    local audio = tracks.list('audio')
    local head = W.section(t('tracks.audio'), G.volume)
    if #audio > 0 then
        local draw = head.draw
        head.id, head.name = 'panel:night', t('tools.night')
        head.fn = function() comfort.night(not S.night) end
        head.draw = function(x,y,a)
            draw(x,y,a)
            W.checkbox(head.id,x+a-180,y+head.h/2,158,head.name,S.night,head.fn)
        end
    end
    local rows = {head}
    for _, track in ipairs(audio) do
        rows[#rows+1] = W.row('panel:a'..track.id, tracks.label(track), function() A.pick(track) end, {on=track.selected})
    end
    if #rows == 1 then rows[2] = W.fact(t('tracks.noAudio'), '') end
    rows[#rows+1] = W.gap
    local subs = tracks.list('sub')
    rows[#rows+1] = W.section(t('tracks.subtitles'), G.cc)
    local doubts = {}
    for i, track in ipairs(tracks.ambiguous()) do doubts[track.id] = i end
    for _, track in ipairs(subs) do
        local text = tracks.label(track)
        if doubts[track.id] and (track.title or '') == '' then text = text..'  '..t('tracks.number', {n=doubts[track.id]}) end
        local original = track.title
        local note = original and original ~= '' and not text:find(original, 1, true) and B.fit(original, 60) or nil
        rows[#rows+1] = W.row('panel:s'..track.id, text, function() A.pick(track) end, {on=tostring(track.id)==mp.get_property('sid'), note=note, h=note and 50 or nil})
    end
    rows[#rows+1] = W.row('panel:off', t('tracks.off'), A.subs_off, {on=mp.get_property('sid') == 'no'})
    if next(doubts) then
        rows[#rows+1] = W.row('panel:doubt', t('tracks.try'), submenu('doubt'), {icon=G.question, arrow=true})
    end
    rows[#rows+1] = W.row('panel:add', t('tracks.add'), A.add_subtitle, {icon=G.add})
    if #subs>1 and mp.get_property('sid')~='no' then
        rows[#rows+1] = W.row('panel:dual', TITLES.secondary, submenu('secondary'),
            {icon=G.cc,arrow=true,value=mp.get_property('secondary-sid','no')~='no' and t('tools.active') or nil})
    end
    sync_rows(rows)
    list(356, rows, function(x, y, a)
        W.checkbox('panel:remember', x+18, y, a-40, t('actions.remember'), S.remember, A.toggle_remember)
    end)
end
function panels.secondary() comfort.secondary(M,W,tracks) end
function panels.doubt()
    local found = tracks.ambiguous()
    if #found == 0 then M.open('tracks'); return end
    local rows, current = {}, 1
    local language = tracks.language(found[1])
    for i, track in ipairs(found) do
        if tostring(track.id)==mp.get_property('sid') then current = i end
        local detail = track.external and B.filename(track['external-filename'] or track.title or '')
            or (track.codec or '')..'  '..t('doubt.number', {n=track.id})
        rows[i] = W.row('panel:try'..i, (tracks.NAMES[language] or t('tracks.subtitles'))..'  '..t('tracks.number', {n=i}), function()
            if tostring(track.id)==mp.get_property('secondary-sid') then comfort.second() end
            mp.set_property('sid', tostring(track.id))
        end, {note=t(track.selected and 'doubt.trying' or 'doubt.try')..'  '..detail, h=50, icon=track.selected and G.cc or G.play, on=track.selected})
    end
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
local function menu(rows, height)
    return function(id, icon, text, fn, value)
        local nested = type(fn) == 'string'
        local action = nested and submenu(fn) or function() M.close(); fn() end
        rows[#rows+1] = W.row('panel:'..id, text, action, {h=height, icon=icon, arrow=nested, value=value})
    end
end
local function request_cast()
    people = false
    B.notify('request-cast', true)
    S.dirty = true
end
mp.register_script_message('candy-cast', function(payload)
    if not B.session.cast then return end
    local packet = B.util.parse_json(payload)
    if type(packet) ~= 'table' then return end
    if type(packet.names) == 'table' then people = packet.names end
    if type(packet.photo) == 'number' then photos[packet.photo] = true end
    S.rows, S.dirty = nil, true
end)
function panels.cast()
    if people == nil then request_cast() end
    local rows, visible = {}, {}
    if not people then rows[1] = W.fact(t('cast.loading'), '')
    elseif #people == 0 then rows[1] = W.row('panel:retry', t('cast.retry'), request_cast, {icon=G.users})
    else
        for i, name in ipairs(people) do
            local function portrait(x, mid)
                if not photos[i] or D.scale < 0.68 then return end
                if W.clip_top and (mid-19/D.scale < W.clip_top or mid+19/D.scale > W.clip_bottom) then return end
                local px, py = math.floor((x+20)*D.scale-14), math.floor(mid*D.scale-19)
                visible[i] = true
                if shown[i] ~= px..':'..py then
                    mp.commandv('overlay-add', 20+i, px, py, 'cast-'..i..'.bgra', 0, 'bgra', 28, 38, 112)
                    shown[i] = px..':'..py
                end
            end
            rows[i] = W.row('panel:cast'..i, name, function() speech.tell(name); S.say(name, 2) end,
                {h=60, portrait=photos[i] and D.scale >= 0.68 and portrait or nil, icon=not (photos[i] and D.scale >= 0.68) and G.users or nil})
        end
    end
    list(380, rows)
    hide_photos(visible)
end
function panels.more()
    local rows = {}
    local height = D.h < 690 and 36 or 40
    local add = menu(rows, height)
    if room.on then
        add('room', G.users, TITLES.room, 'room', tostring(#room.people))
        add('chat', G.message, t('titles.chat'), chat.open)
    end
    if B.session.cast then add('cast', G.users, TITLES.cast, 'cast') end
    add('tracks', G.cc, TITLES.tracks, 'tracks')
    -- In a room everybody has the same menu, even if some don't have the next episode.
    if room.on or #S.queue > 0 or #(cfg.episodes or {}) > 1 then add('list', G.list, t('more.list'), 'list') end
    if room.on or episode.upcoming() then add('next', G.next, t('actions.next'), episode.next) end
    add('speed', G.speed, TITLES.speed, 'speed', B.rate(S.speed))
    if not room.on then add('timer', G.clock, TITLES.timer, 'timer', comfort.label()) end
    rows[#rows+1] = W.gap
    add('lines', G.search, TITLES.lines, 'lines')
    add('marks', G.cut, TITLES.marks, 'marks')
    add('shot', G.camera, TITLES.captures, 'captures')
    rows[#rows+1] = W.gap
    add('full', S.fullscreen and G.window or G.full, t(S.fullscreen and 'actions.exitFullScreen' or 'actions.fullScreen'), window.fullscreen)
    add('float', G.float, t('actions.float'), window.float)
    add('picture', G.sliders, TITLES.picture, 'picture')
    if cfg.discord and not cfg.private then
        rows[#rows+1] = W.row('panel:discord', t('more.discord'), function()
            S.hideDiscord = not S.hideDiscord
            S.save()
            S.say(t(S.hideDiscord and 'more.discordOff' or 'more.discordOn'), 3)
        end, {h=height, icon=G.share, on=not S.hideDiscord, switch=true})
    end
    add('help', G.help, TITLES.help, 'help')
    list(320, rows)
end
function panels.captures()
    local rows = {}
    local add = menu(rows, D.h < 520 and 35 or 44)
    if not cfg.private then
        add('favorite', G.flag, t('tools.favorite'), A.favorite)
        rows[#rows+1] = W.gap
    end
    add('copy', G.copy, t('tools.copy'), function() A.copy(false) end)
    add('clean', G.copy, t('tools.clean'), function() A.copy(true) end)
    add('save', G.camera, t('tools.png'), A.capture)
    list(350,rows)
end
function panels.timer()
    local rows = {}
    if S.timer then
        rows[1] = W.fact(t(('tools.'..S.timer.action)),comfort.label())
        rows[2] = W.row('panel:cancel',t('tools.cancel'),comfort.cancel,{icon=G.close})
    else
        local actions = {'pause','close','suspend','shutdown'}
        rows[1] = W.choice('panel:action',t('tools.action'),t(('tools.'..comfort.action)),function(d)
            for i, value in ipairs(actions) do
                if value == comfort.action then comfort.action=actions[(i-1+d)%#actions+1]; break end
            end
            S.dirty = true
        end)
        if comfort.action=='suspend' or comfort.action=='shutdown' then
            rows[#rows+1] = W.fact(t('tools.warning'),'30 s')
        end
        rows[#rows+1] = W.row('panel:end',t('tools.end'),function()
            comfort.at_end = not comfort.at_end
        end,{switch=true,on=comfort.at_end,h=38})
        if not comfort.at_end then
            rows[#rows+1] = W.stepper('panel:minutes',t('tools.minutes'),tostring(comfort.minutes), function(d)
                local step = (comfort.minutes<5 or (comfort.minutes==5 and d<0)) and 1 or 5
                comfort.minutes=math.max(1,math.min(180,comfort.minutes+d*step))
            end)
        end
        rows[#rows+1] = W.gap
        local start = comfort.at_end and t('tools.enable') or t('tools.start',{n=comfort.minutes})
        rows[#rows+1] = W.row('panel:start',start,function() comfort.arm(comfort.at_end); M.close() end,{icon=G.clock,h=38})
    end
    list(365,rows)
end
function panels.picture()
    local rows = {}
    local add = menu(rows, 42)
    rows[#rows+1] = W.row('panel:image', TITLES.smooth, submenu('smooth'),
        {h=54, icon=G.moon, arrow=true, note=image.engine()})
    add('scale', G.scale, TITLES.scale, 'scale', scaler.NAMES[scaler.wanted])
    rows[#rows+1] = W.choice('panel:deband',t('tools.deband'),t(('tools.level'..(S.deband or 0))),
        function(d) comfort.deband(((S.deband or 0)+d)%4) end)
    rows[#rows+1] = W.gap
    rows[#rows+1] = W.row('panel:fps', t('more.fps'), fps.toggle, {h=42, icon=G.screen, on=S.fps, switch=true})
    add('defect', G.flag, t('defect.mark'), A.defect)
    add('diag', G.chart, TITLES.diagnosis, 'diagnosis')
    list(338, rows)
end
function panels.smooth()
    local compare = S.compare
    if not compare and not room.on then S.panel = nil; return end
    local function use(on)
        if compare then image.replay(on) elseif on ~= image.on() then image.set(on, true) end
    end
    local C = T.C
    local a, x, y = 340, D.w-368, 26
    local on = image.on()
    local key = not lossless.available and lossless.why and 'lossless.why.'..lossless.why
    local why = key and t(key)
    local options = lossless.available and 46 or why and 62 or 0
    local models = lossless.available and D.h > 420 and 46 or 0
    local high = 262+options+models-(compare and 0 or 46)
    W.box(x, y, a, high)
    W.header(x, y, a, TITLES.smooth, M.close)
    if compare then
        D.label(x+24, y+76, t('smooth.compare'), 18, C.fg, 4)
        D.label(x+24, y+101, B.clock(compare.a)..' – '..B.clock(compare.b)..'  ('..t('smooth.length', {n=math.floor(compare.b-compare.a+0.5)})..')', 16, C.dim, 4, T.TEXT)
    else
        D.label(x+24, y+77, t('room.onlyYou'), 16, C.dim, 4, T.TEXT)
        D.label(x+24, y+99, t('room.noCompare'), 16, C.dim, 4, T.TEXT)
    end
    W.button('panel:original', x+24, y+122, 142, 38, t('modes.original'), function() use(false) end, {fill=not on and C.accent or C.soft, color=not on and C.on or C.fg})
    W.button('panel:fluid', x+174, y+122, 142, 38, t('modes.smooth'), function() use(true) end,
        {fill=on and C.accent or C.soft, color=on and C.on or C.fg, icon=G.moon, width=76})
    if compare then
        W.button('panel:again', x+24, y+168, 292, 38, t('smooth.again'), function() image.replay() end, {fill=C.soft, icon=G.retry, width=160})
    else y = y-46 end
    if models > 0 then
        local using = lossless.on() and lossless.model()
        for i, choice in ipairs(tune.list('lsfg')[1].choices) do
            local chosen = choice[1] == using
            W.button('panel:model'..i, x+24+99*(i-1), y+214, 94, 38, choice[1] == 'light' and t('smooth.light') or choice[2], function()
                tune.set('lsfg', 'model', choice[1])
                lossless.retune()
                use(true)
                if not lossless.on() then S.say(t('smooth.onlyMpv'), 4) end
            end, {size=15, fill=chosen and C.accent or C.soft, color=chosen and C.on or C.fg, name=chosen and t('states.selected', {name=choice[2]}) or choice[2]})
        end
    end
    if why then
        -- Saying why it isn't there is more useful than a shorter panel.
        D.rounded(x+24, y+214, 292, 52, 9, C.soft)
        D.glyph(x+36, y+240, G.info, 17, C.dim, 4)
        D.label(x+64, y+230, 'Lossless Scaling', 15, C.fg, 4)
        D.label(x+64, y+250, why, 13, C.dim, 4, T.TEXT)
    elseif options > 0 then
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
        W.fact(t('diagnosis.source'), string.format('%d × %d  %s', mp.get_property_number('width', 0), mp.get_property_number('height', 0), video.codec or none)),
        W.fact(t('diagnosis.videoRate'), rate('container-fps', 'units.fps')),
        W.fact(t('diagnosis.displayRate'), rate('display-fps', 'units.hertz')),
        W.fact(t('diagnosis.decoding'), hwdec ~= 'no' and 'GPU ('..hwdec..')' or 'CPU'),
        W.gap,
        W.fact(t('diagnosis.wanted'), t(image.wanted and 'modes.smooth' or 'modes.original')),
        W.fact(t('diagnosis.active'), on and t('modes.smooth')..' ('..(not sync and t('diagnosis.waiting') or lossless.on() and lossless.name() or 'mpv')..')'
            or t('modes.original')),
        W.fact(t('diagnosis.sync'), t(sync and 'diagnosis.syncOn' or 'diagnosis.syncOff')),
        W.fact(TITLES.scale, scaler.NAMES[scaler.wanted]..(scaler.active() ~= scaler.wanted and ' ('..t('diagnosis.noEffect')..')' or '')),
        W.fact(t('diagnosis.cost'), t('units.milliseconds', {n=B.decimal('%.1f', scaler.cost())})..(lossless.on() and ' + Lossless Scaling' or '')),
        W.gap,
        W.fact(t('diagnosis.dropped'), count('frame-drop-count')),
        W.fact(t('diagnosis.undecoded'), count('decoder-frame-drop-count')),
        W.fact(t('diagnosis.mistimed'), count('mistimed-frame-count')),
        W.fact(t('diagnosis.distinct'), lossless.on() and lossless.rate and string.format('%.0f', lossless.rate) or t('diagnosis.unmeasured')),
    }
    if B.session.remote then
        rows[#rows+1] = W.gap
        rows[#rows+1] = W.fact(t('diagnosis.ahead'), t('units.seconds', {n=math.floor(mp.get_property_number('demuxer-cache-duration', 0))}))
    end
    for i, row in ipairs(rows) do
        if row ~= W.gap then row.id = 'panel:metric'..i end
    end
    list(410, rows)
end
function panels.help()
    if not S.rows then
        S.rows = {}
        for i, item in ipairs(cfg.help or {}) do
            if room.on or not B.contains({'room', 'chat'}, item[1]) then
                S.rows[#S.rows+1] = W.fact(item[2], B.keyname(cfg.keys[item[1]]), 'panel:h'..i)
            end
        end
        if room.on then S.rows[#S.rows+1] = W.fact(t('room.reactions'), '1 – '..#room.KINDS, 'panel:h0') end
        S.rows[#S.rows+1] = W.gap
        for i, item in ipairs({{t('help.walk'), B.keyname('TAB')}, {TITLES.more, t('help.rightClick')}, {t('help.back'), B.keyname('ESC')}}) do
            S.rows[#S.rows+1] = W.fact(item[1], item[2], 'panel:hh'..i)
        end
    end
    list(410, S.rows)
end
for name, draw in pairs({marks=require 'panel_marks', list=require 'panel_list', scale=require 'panel_scale', lines=lines.draw,
    speed=require 'panel_speed', room=require 'panel_room',
    tune=require 'panel_tune'.scaler, lsfg=require 'panel_tune'.lossless}) do
    panels[name] = function() draw(M) end
end
return M
