-- Ratón, teclado y botones de los auriculares.
local B = require 'base'
local S = require 'state'
local D = require 'draw'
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
local cfg = B.cfg

-- Ratón -------------------------------------------------------------------------

local function contains(b)
    return b and b.w > 0 and W.mx >= b.x and W.mx <= b.x+b.w and W.my >= b.y and W.my <= b.y+b.h
end
local function under_mouse()
    local mouse = mp.get_property_native('mouse-pos', {})
    W.mx, W.my = (mouse.x or 0)/D.scale, (mouse.y or 0)/D.scale
    for i = #W.hits, 1, -1 do
        local b = W.hits[i]
        if contains(b) then return b end
    end
end
local function slide_to(done)
    local s = S.drag.slide
    S.drag.value = math.max(0, math.min(1, (W.mx-s.x)/s.w))
    s.set(S.drag.value, done)
end
local function press()
    S.focus, S.keyboard = nil, nil
    local b = under_mouse()
    if b and b.slide then
        S.drag = {id=b.id, slide=b.slide}
        slide_to(false)
    elseif b then
        b.fn()
        S.wake()
    elseif S.card then
        if S.card.kind == 'fluid' then S.card = nil end
    elseif S.panel then
        if not contains(W.panel) then panels.close() end
    elseif S.floating or (not S.fullscreen and W.my < 76) then S.wake(); window.drag()
    elseif screen.near then S.wake()
    else A.pause() end
    screen.draw()
end
local function release()
    if not S.drag then return end
    slide_to(true)
    S.drag = nil
    S.wake()
    S.save()
end
mp.add_forced_key_binding('mouse_move', 'candy-move', function()
    if S.drag then
        under_mouse()
        slide_to(false)
    else
        -- El centro del vídeo queda despejado: la barra aparece al acercarse a un borde.
        if screen.near or S.focus then S.wake() end
        -- Al volver al ratón, la barra vuelve a ocultarse y Espacio vuelve a pausar.
        if not S.panel and not S.card then S.focus = nil end
    end
    S.dirty = true
end)
-- Las secciones que se activan después tienen prioridad en su zona
mp.set_key_bindings({{'mbtn_left', press}, {'mbtn_left_dbl', function() if not S.card and not S.panel then window.fullscreen() end end}}, 'candy-video', 'force')
mp.enable_key_bindings('candy-video', 'allow-hide-cursor')
for _, name in ipairs({'candy-head', 'candy-bar', 'candy-panel'}) do
    mp.set_key_bindings({{'mbtn_left', release, press}, {'mbtn_left_dbl', 'ignore'}}, name, 'force')
    mp.set_mouse_area(0, 0, 0, 0, name)
    mp.enable_key_bindings(name)
end
mp.add_forced_key_binding('mbtn_right', 'candy-menu', function()
    if not S.card and not S.floating then panels.open('more') end
end)

-- Foco --------------------------------------------------------------------------

local function move_focus(step)
    S.wake()
    screen.draw()
    local list = {}
    for _, b in ipairs(W.hits) do if not b.under then list[#list+1] = b end end
    if #list == 0 then return end
    if S.panel then
        -- Las filas ocultas ocupan su lugar en el orden de lectura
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
local ORIGIN = {tracks='bar:tracks', doubt='bar:tracks', more='bar:more', list='bar:list', speed='bar:speed'}
local WRITTEN = {SPACE=' ', SHARP='#'}
local function escape()
    local card = S.card
    if card and (card.kind == 'fluid' or (card.kind == 'next' and not card.done)) then dismiss()
    elseif card then S.quit()
    elseif S.panel and S.parent then S.parent()
    elseif S.panel then
        -- El foco vuelve al botón que abrió el panel
        local from, keyboard = ORIGIN[S.panel], S.focus ~= nil or S.keyboard
        panels.close()
        if keyboard then S.focus = from end
    elseif S.focus then S.focus = nil; S.last = -math.huge
    elseif S.floating then window.float()
    elseif S.fullscreen then window.fullscreen()
    else S.quit() end
end

-- Teclas ------------------------------------------------------------------------

local function horizontal(dir)
    if S.card or S.panel == 'speed' then return move_focus(dir) end
    if S.focus == 'bar:volume' then return A.volume(dir*5) end
    if S.compare then return end
    A.seek(dir*cfg.seek)
end
local function vertical(dir)
    if S.panel == 'speed' and S.focus and S.focus:match('^panel:rate') then
        local index = tonumber(S.focus:sub(-1))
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
        if not (S.undo and marks.undo() or marks.skip()) then S.say('Aquí no hay nada que saltar') end
    end,
    marks=function() panels.open('marks') end, phrase=function() panels.open('lines') end, again=dialogue.again,
    smooth=function() if not S.compare then image.set(not image.on()) end end,
    scale=scaler.toggle,
    compare=function() panels.compare(); image.replay(not image.on()) end,
    full=window.fullscreen, shot=A.capture, diagnosis=function() panels.open('diagnosis') end, help=function() panels.open('help') end,
    hide=function() panels.close(); S.focus = nil; S.hidden = true; S.last = -math.huge end, quit=S.quit,
}
local quiet = {hide=true, shot=true, time=true, defect=true}
local always = {pause=true, back=true, forward=true, louder=true, quieter=true, full=true, quit=true, mute=true, time=true}
local repeated = {back=true, forward=true, louder=true, quieter=true}
for name, fn in pairs(actions) do
    local key = cfg.keys[name]
    if key and key ~= '' then
        local letter = WRITTEN[key] or (B.length(key) == 1 and key)
        mp.add_forced_key_binding(key, 'candy-'..name, function()
            if S.panel == 'lines' and letter then lines.type(letter); return screen.draw() end
            if S.card and S.card.kind ~= 'fluid' and not always[name] then return end
            if not quiet[name] then S.wake() end
            fn()
            screen.draw()
        end, {repeatable=repeated[name] or false})
    end
end
local function bind(key, fn, options)
    mp.add_forced_key_binding(key, 'candy-fixed-'..key, function() fn(); screen.draw() end, options)
end
bind('TAB', function() move_focus(1) end, {repeatable=true})
bind('Shift+TAB', function() move_focus(-1) end, {repeatable=true})
local function enter()
    if S.focus then activate()
    elseif S.panel == 'lines' then lines.first()
    elseif S.panel or S.card then move_focus(1)
    else window.fullscreen() end
end
bind('ENTER', enter)
bind('KP_ENTER', enter)
bind('ESC', escape)
bind('Alt+ENTER', window.fullscreen)
bind('HOME', function() if S.focus == 'bar:time' then A.seek_to(0) end end)
bind('END', function() if S.focus == 'bar:time' then A.seek_to(S.duration-1) end end)
for key, dir in pairs({WHEEL_UP=1, WHEEL_DOWN=-1}) do
    bind(key, function()
        if S.panel then S.scroll = math.max(0, S.scroll-dir) elseif not S.card then A.volume(dir*5) end
    end, {repeatable=true})
end

-- Auriculares y teclado multimedia. Funcionan aunque la ventana no tenga el foco.
local function hold(on) if not S.card then mp.set_property_bool('pause', on) end end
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
