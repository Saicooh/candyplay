local B = require 'base'
local S = require 'state'
local W = require 'widgets'
local A = require 'actions'
local image = require 'image'
local scaler = require 'scaler'
local episode = require 'episode'
local marks = require 'marks'
local dialogue = require 'dialogue'
local lines = require 'panel_lines'
local panels = require 'panels'
local screen = require 'screen'
local speech = require 'speech'
local window = require 'window'
local room = require 'room'
local chat = require 'chat'
local cfg = B.cfg
local SPEED_SLIDER = 'panel:speed-slider'

local function contains(b)
    return b and b.w > 0 and W.mx >= b.x and W.mx <= b.x+b.w and W.my >= b.y and W.my <= b.y+b.h
end
local function under_mouse()
    screen.pointer()
    for i = #W.hits, 1, -1 do
        local b = W.hits[i]
        if contains(b) then return b end
    end
end
local function slide_to(done)
    local s = S.drag.slide
    local fraction = s.y and (W.my-s.y-S.drag.grab)/s.h or (W.mx-s.x-S.drag.grab)/s.w
    local value = math.max(0, math.min(1, fraction))
    if done or value ~= S.drag.value then
        S.drag.value = value
        s.set(value, done)
    end
end
-- mpv tells the first click of a double one as any other, and in a room it would stop everybody for a moment.
local DOUBLE = mp.get_property_number('input-doubleclick-time', 300)/1000
local click
local function press_video()
    if not room.on then return A.pause() end
    if click then
        click:kill()
        click = nil
    else
        click = mp.add_timeout(DOUBLE, function()
            click = nil
            A.pause()
            screen.draw()
        end)
    end
end
local function press()
    S.focus, S.keyboard = nil, nil
    local b = under_mouse()
    -- Whatever is pressed outside, the text stays there and the keys go back to the video.
    local talking = chat.over()
    if not talking then chat.rest() end
    if b and b.slide then
        if b.id == SPEED_SLIDER then S.focus = b.id end
        S.drag = {id=b.id, slide=b.slide, update=slide_to, grab=0}
        if b.slide.y then
            -- Use the position at press time, even if the last mouse move has not drawn yet.
            local offset = W.my-b.slide.thumb_y
            S.drag.grab = offset >= 0 and offset <= b.slide.thumb and offset or b.slide.thumb/2
        elseif b.slide.thumb_x then
            -- Grabbing the edge of the knob should not change a precise speed.
            local offset = W.mx-b.slide.thumb_x
            if math.abs(offset) <= b.slide.radius then S.drag.grab = offset end
        end
        slide_to(false)
    elseif b then
        b.fn()
        if talking then S.pointed = B.now() else S.wake() end
    elseif talking then S.pointed = B.now()
    elseif S.card then
        if S.card.kind == 'fluid' then S.card = nil end
    elseif S.panel then
        if not contains(W.panel) then panels.close() end
    elseif S.floating or (not S.fullscreen and W.my < 76) then S.wake(); window.drag()
    elseif screen.near then S.wake()
    else press_video() end
    screen.draw()
end
local function release()
    if not S.drag then return end
    screen.pointer()
    slide_to(true)
    S.drag = nil
    S.wake()
    S.save()
end
local function moved()
    screen.moved = true
    if S.focus then S.wake() end
    if not S.panel and not S.card then S.focus = nil end
    S.dirty = true
end
mp.add_forced_key_binding('mouse_move', 'candy-move', moved)
-- Later bindings take precedence where mouse areas overlap.
mp.set_key_bindings({{'mbtn_left', press}, {'mbtn_left_dbl', function() if not S.card and not S.panel then window.fullscreen() end end}}, 'candy-video', 'force')
mp.enable_key_bindings('candy-video', 'allow-hide-cursor')
local function button_area(name)
    mp.set_key_bindings({{'mbtn_left', release, press}, {'mbtn_left_dbl', 'ignore'}}, name, 'force')
    mp.set_mouse_area(0, 0, 0, 0, name)
    mp.enable_key_bindings(name)
end
for _, name in ipairs({'candy-head', 'candy-bar', 'candy-panel'}) do button_area(name) end
mp.add_forced_key_binding('mbtn_right', 'candy-menu', function()
    if not S.card and not S.floating then panels.open('more') end
end)

local function move_focus(step)
    S.wake()
    screen.draw()
    local list = {}
    for _, b in ipairs(W.hits) do if not b.under and b.id ~= 'panel:scroll' then list[#list+1] = b end end
    if #list == 0 then return end
    if S.panel then
        for i, b in ipairs(list) do b.order = b.order or (b.id == 'panel:close' and 1e6 or 1e5)+i end
        table.sort(list, function(a, b) return a.order < b.order end)
    end
    local at = step > 0 and 0 or #list+1
    for i, b in ipairs(list) do if b.id == S.focus then at = i end end
    if at == 0 and not S.panel and not S.card then
        for i, b in ipairs(list) do if b.id == 'bar:pause' then at = i-1 end end
    end
    local b = list[(at+step-1)%#list+1]
    S.focus = b.id
    speech.tell(b.name)
    screen.draw()
end
local function activate()
    for _, b in ipairs(W.hits) do
        if b.id == S.focus then
            if b.slide then return A.pause() end
            b.fn()
            S.wake()
            return true
        end
    end
end
local function dismiss()
    if S.card.resume then mp.set_property_bool('pause', false) end
    S.card = nil
end
local ORIGIN = {tracks='bar:tracks', doubt='bar:tracks', more='bar:more', list='bar:list', speed='bar:speed', room='bar:room'}
local WRITTEN = {SPACE=' ', SHARP='#'}
local function written(key) return WRITTEN[key] or (B.length(key) == 1 and key) end
local function escape()
    local card = S.card
    if card and (card.kind == 'fluid' or (card.kind == 'next' and not card.done)) then dismiss()
    elseif card and card.kind == 'power' then require('comfort').cancel()
    elseif card and card.till and room.on then card.till, card.held = nil, true
    elseif card then S.quit()
    elseif S.panel and S.parent then S.parent()
    elseif S.panel then
        local from, keyboard = ORIGIN[S.panel], S.keyboard or (S.focus ~= nil and S.focus ~= SPEED_SLIDER)
        panels.close()
        if keyboard then S.focus = from end
    elseif chat.frame() then chat.close()
    elseif S.focus then S.focus = nil; S.last = -math.huge
    elseif S.floating then window.float()
    elseif S.fullscreen then window.fullscreen()
    else S.quit() end
end

local function horizontal(dir)
    if S.card then return move_focus(dir) end
    if S.panel == 'speed' then
        if S.focus == SPEED_SLIDER then return A.speed(S.speed+dir*0.01) end
        -- Right still enters the preset grid. Tab starts on the slider.
        if not S.focus then S.focus = SPEED_SLIDER end
        return move_focus(dir)
    end
    if S.focus == 'bar:volume' then return A.volume(dir*5) end
    if S.compare then return end
    A.seek(dir*cfg.seek)
end
local function vertical(dir)
    if S.focus == SPEED_SLIDER then return A.speed(S.speed+dir*0.01) end
    if S.panel == 'speed' and S.focus and S.focus:match('^panel:rate') then
        local index = tonumber(S.focus:sub(-1))
        if W.panel and W.panel.single_row then return move_focus(-index) end
        return move_focus(index <= 3 and 3 or -3)
    end
    if S.panel or S.card then return move_focus(-dir) end
    A.volume(dir*5)
end
local actions = {
    pause=function() if S.focus then activate() elseif S.card then move_focus(1) else A.pause() end end,
    back=function() horizontal(-1) end, forward=function() horizontal(1) end,
    louder=function() vertical(1) end, quieter=function() vertical(-1) end,
    mute=A.mute, tracks=function() panels.open('tracks') end, list=function() panels.open('list') end,
    next=episode.next, time=A.time, defect=A.defect, float=window.float,
    intro=function()
        if not (S.undo and marks.undo() or marks.skip()) then S.say(B.t('marks.nothing')) end
    end,
    marks=function() panels.open('marks') end, phrase=function() panels.open('lines') end, again=dialogue.again,
    smooth=function() if not S.compare then image.set(not image.on()) end end,
    scale=scaler.toggle,
    compare=function()
        if room.shared() then return end
        panels.compare()
        image.replay(not image.on())
    end,
    full=window.fullscreen, shot=A.capture, diagnosis=function() panels.open('diagnosis') end, help=function() panels.open('help') end,
    hide=function() panels.close(); S.focus = nil; S.last, S.pointed = -math.huge, nil end, quit=S.quit,
    room=function() panels.open('room') end,
}
local quiet = {hide=true, shot=true, time=true, defect=true}
local always = {pause=true, back=true, forward=true, louder=true, quieter=true, full=true, quit=true, mute=true, time=true}
local repeated = {back=true, forward=true, louder=true, quieter=true}
for name, fn in pairs(actions) do
    local key = cfg.keys[name]
    if key and key ~= '' and (room.on or name ~= 'room') then
        local letter = written(key)
        mp.add_forced_key_binding(key, 'candy-'..name, function()
            if S.panel == 'lines' and letter then lines.type(letter); return screen.draw() end
            if S.card and S.card.kind ~= 'fluid' and not always[name] then return end
            if not quiet[name] then S.wake() end
            fn()
            screen.draw()
        end, {repeatable=repeated[name] or false})
    end
end
local fixed = {}
local function bind(key, fn, options)
    fixed[key] = fn
    mp.add_forced_key_binding(key, 'candy-fixed-'..key, function() fn(); screen.draw() end, options)
end
bind('TAB', function() move_focus(1) end, {repeatable=true})
bind('Shift+TAB', function() move_focus(-1) end, {repeatable=true})
local function enter()
    if S.focus == SPEED_SLIDER then panels.close()
    elseif S.focus then activate()
    elseif S.panel == 'lines' then lines.first()
    elseif S.panel or S.card then move_focus(1)
    else window.fullscreen() end
end
bind('ENTER', enter)
bind('KP_ENTER', enter)
bind('ESC', escape)
bind('Alt+ENTER', window.fullscreen)
bind('HOME', function()
    if S.focus == SPEED_SLIDER then A.speed(B.min_speed) elseif S.focus == 'bar:time' then A.seek_to(0) end
end)
bind('END', function()
    if S.focus == SPEED_SLIDER then A.speed(B.max_speed) elseif S.focus == 'bar:time' then A.seek_to(S.duration-1) end
end)
for key, dir in pairs({WHEEL_UP=1, WHEEL_DOWN=-1}) do
    bind(key, function()
        if S.panel == 'speed' then A.speed(S.speed+dir*0.05)
        elseif S.panel then S.scroll = math.max(0, S.scroll-dir)
        elseif chat.wheel(dir) then return
        elseif not S.card then A.volume(dir*5) end
    end, {repeatable=true})
end

local function hold(on)
    if S.card or room.blocked() then return end
    -- The room already keeps mpv paused while it waits, and any change means giving up the wait.
    if room.on and S.pause and not room.still() then
        if on then A.pause() end
    else mp.set_property_bool('pause', on) end
end
bind('PLAYPAUSE', A.pause)
for _, key in ipairs({'PLAY', 'PLAYONLY'}) do bind(key, function() hold(false) end) end
for _, key in ipairs({'PAUSE', 'PAUSEONLY', 'STOP'}) do bind(key, function() hold(true) end) end
local mode = cfg.mediaKeys or 'episode'
local function media(dir)
    if mode == 'off' or (S.card and S.card.kind ~= 'next') then return end
    if mode == 'seek' then return A.seek(dir*cfg.seek) end
    if S.card and dir > 0 then return episode.go_next() end
    if dir > 0 then episode.next() else episode.previous() end
end
bind('NEXT', function() media(1) end)
bind('PREV', function() media(-1) end)
bind('FORWARD', function() if mode ~= 'off' then A.seek(cfg.seek) end end)
bind('REWIND', function() if mode ~= 'off' then A.seek(-cfg.seek) end end)

if room.on then
    local names = {'candy-room'}
    local function add(key, fn, options)
        if not room.free(key) then return end
        names[#names+1] = 'candy-room-'..key
        mp.add_forced_key_binding(key, names[#names], function()
            if S.panel == 'lines' and #key == 1 then lines.type(key) else fn() end
            screen.draw()
        end, options)
    end
    for i = 1, #room.KINDS do add(tostring(i), function() room.react(room.KINDS[i]) end, {repeatable=true}) end
    -- mpv's own shortcuts would only change this player.
    for key, by in pairs({['[']=1/1.1, [']']=1.1, ['{']=0.5, ['}']=2}) do
        add(key, function() A.speed(S.speed*by) end, {repeatable=true})
    end
    add('BS', function() A.speed(1) end)
    -- The rest of mpv's own keys: jumps and pauses need permission, and what only this player would do is off.
    for _, b in ipairs(mp.get_property_native('input-bindings', {})) do
        local command = b.cmd or ''
        if b.section == 'default' and not fixed[b.key] and not command:find('^script') then
            if B.has(command, {'frame-', 'loop', 'playlist-'}) then add(b.key, room.shared)
            elseif B.has(command, {'seek', 'chapter', 'pause'}) then
                add(b.key, function() if not room.blocked() then mp.command(command) end end, {repeatable=true})
            end
        end
    end
    for _, name in ipairs({'candy-door', 'candy-force', 'candy-chatbox'}) do button_area(name) end
    room.finally(function()
        for _, name in ipairs(names) do mp.remove_key_binding(name) end
        for _, name in ipairs({'candy-door', 'candy-force', 'candy-chatbox'}) do mp.disable_key_bindings(name) end
    end)
    -- The mouse and the keys of a headset or of a multimedia keyboard don't write.
    local others = {MOUSE_MOVE=moved, WHEEL_UP=fixed.WHEEL_UP, WHEEL_DOWN=fixed.WHEEL_DOWN}
    for _, key in ipairs({'PLAYPAUSE', 'PLAY', 'PLAYONLY', 'PAUSE', 'PAUSEONLY', 'STOP'}) do others[key] = fixed[key] end
    chat.bind(cfg.keys.chat, function()
        local letter = S.panel == 'lines' and written(cfg.keys.chat)
        if letter then lines.type(letter) else chat.open() end
        screen.draw()
    end, others, {'candy-head', 'candy-bar', 'candy-panel', 'candy-door', 'candy-force', 'candy-chatbox'})
    if type(cfg.draft) == 'string' then chat.resume(cfg.draft) end
end
