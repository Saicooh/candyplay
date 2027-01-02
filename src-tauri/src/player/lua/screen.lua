local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local bar = require 'bar'
local cards = require 'cards'
local panels = require 'panels'
local episode = require 'episode'
local marks = require 'marks'
local timeline = require 'timeline'
local thumbs = require 'thumbs'
local window = require 'window'
local fps = require 'fps'
local image = require 'image'
local room = require 'room'
local company = require 'room_screen'
local chat = require 'chat'
local floats = require 'floats'
local people = require 'people'
local G, cfg, session, now = T.G, B.cfg, B.session, B.now
local t = B.t
local M = {}
local overlay = mp.create_osd_overlay('ass-events')
local shown, shown_w, shown_h = '', nil, nil

local BAR_HEIGHT = 108
local BAR_FADE = 0.24
local areas = {}
local function area(name, on, x, y, a, b)
    local k = D.scale
    local key = on and string.format('%d,%d,%d,%d', x*k, y*k, (x+a)*k, (y+b)*k) or ''
    if areas[name] == key then return end
    areas[name] = key
    if on then mp.set_mouse_area(x*k, y*k, (x+a)*k, (y+b)*k, name)
    else mp.set_mouse_area(0, 0, 0, 0, name) end
end
local subtitle_pos, secondary_pos = 100, 0
local function lift_subtitles(visible)
    local lift = visible and (T.skin.bar and 146 or 136) or chat.line() and 78 or 0
    -- Reserve space for subtitles between the panel and timeline in narrow windows.
    W.caption_space = 0
    local dual = tonumber(mp.get_property('secondary-sid'))
    if visible and S.panel and D.w < 1120 and tonumber(mp.get_property('sid')) then
        lift = T.skin.bar and 104 or 90
        W.caption_space = math.ceil(D.h*(dual and 0.23 or 0.18))
    end
    local target = math.min(S.subPos or 100, math.floor(100-lift/D.h*100))
    local second = math.max(S.secondPos or 0, visible and math.ceil(72/D.h*100) or 0)
    if dual and W.caption_space > 0 and second < 45 then second = math.max(0,target-14) end
    if second ~= secondary_pos and dual then
        mp.set_property_number('secondary-sub-pos', second)
        secondary_pos = second
    end
    if target ~= subtitle_pos then
        mp.set_property_number('sub-pos', target)
        subtitle_pos = target
    end
end
local gradient
local function shade()
    -- Align gradient bands to whole pixels to avoid seams.
    local w, h = D.w, D.h
    local short = W.caption_space > 0
    if D.opacity == 1 and gradient and gradient.w == w and gradient.h == h and gradient.scale == D.scale and gradient.short == short then
        D.data[#D.data+1] = gradient.text
        return
    end
    local start = #D.data+1
    local band = math.max(1, math.floor(3*D.scale+0.5))/D.scale
    local count = math.floor(125/band)
    for i = 0, count-1 do D.rect(0, band*i, w, band, '000000', 32+math.floor(223*(i/count)^1.45)) end
    if not T.skin.bar then
        local count_bottom = math.floor(math.min(short and 138 or 194, h*0.44)/band)
        for i = 1, count_bottom do
            local t = math.max(0, (i/count_bottom-0.22)/0.78)
            D.rect(0, h-band*i, w, band, '0B0B11', 12+math.floor(243*t*t*(3-2*t)))
        end
    end
    if D.opacity == 1 then
        gradient = {w=w, h=h, scale=D.scale, short=short, text=table.concat(D.data, '\n', start)}
    end
end
local function floating(active)
    local w, h = D.w, D.h
    T.with(T.over, function()
        if active then D.rect(0, 0, w, h, '000000', 120) end
        W.button('float:back', w-52, 10, 42, 38, '', window.float, {icon=G.window, size=15, fill='1B1B21', name=t('window.unfloat')})
        if active then
            W.button('float:close', 10, 10, 42, 38, '', S.quit, {icon=G.back, size=15, fill='1B1B21', name=t('actions.quit')})
            local still = room.still()
            W.button('float:pause', w/2-32, h/2-30, 64, 60, '', require('actions').pause, {icon=still and G.play or G.pause, size=30, name=t(still and 'actions.play' or 'actions.pause')})
            D.label(14, h-24, B.clock(S.position)..' / '..B.clock(S.duration), 16, 'FFFFFF', 4)
        end
        local ratio = S.duration > 0 and math.min(1, S.position/S.duration) or 0
        D.rect(0, h-4, w, 4, 'FFFFFF', 170)
        D.rect(0, h-4, w*ratio, 4, T.skin.accent)
    end)
end

function M.pointer()
    local mouse = mp.get_property_native('mouse-pos', {})
    W.mouse_in = mouse.hover == true
    W.mx, W.my = (mouse.x or 0)/D.scale, (mouse.y or 0)/D.scale
    M.near = W.mouse_in and (S.floating or W.my > D.h-130 or W.my < 76)
end
-- With the chat open, only going to the edges brings the controls up. The rest just shows the pointer.
local function point()
    if chat.over() or (chat.frame() and not M.near) then S.pointed, S.dirty = now(), true else S.wake() end
end
local function measure()
    local ow, oh = mp.get_osd_size()
    if not ow or ow < 1 or oh < 1 then return false end
    local hidpi = mp.get_property_number('display-hidpi-scale', 1)
    D.scale = math.max(math.min(ow/1280, oh/720), hidpi*(S.floating and 0.8 or 0.95))*cfg.size/100
    if not S.floating then D.scale = math.min(D.scale, ow/620, oh/360) end
    -- libass takes an integer resolution. Match it before mapping the pointer and the gradient.
    D.h = math.ceil(oh/D.scale)
    D.scale, D.w = oh/D.h, ow*D.h/oh
    M.pointer()
    return true
end
local last_draw, frame, animating = -math.huge, 1/60, false
local SKIP_SECONDS, SKIP_FADE = 6, 0.4
local SKIP_WIDTH, SKIP_HEIGHT = 176, 38
local skip_range, skip_until, skip_hovered
local function skip_prompt(blocked, x, y)
    local target = marks.target()
    -- Identify the segment by its start, even when mpv refreshes the chapter list.
    if not target or not skip_range or target.kind ~= skip_range.kind or target.from ~= skip_range.from then
        skip_range, skip_until, skip_hovered = target, nil, false
    end
    local was_hovered = skip_hovered
    skip_hovered = false
    if blocked then return end
    if S.undo then return S.undo, 1 end
    if not target then return end
    if target.kind.id == 'preview' then return target, 1 end

    -- Start on first display. Waking the controls never restarts this clock.
    skip_until = skip_until or last_draw+SKIP_SECONDS
    if last_draw >= skip_until and not was_hovered then return end
    skip_hovered = W.over(x, y, SKIP_WIDTH, SKIP_HEIGHT)
    if skip_hovered then return target, 1 end
    -- Allow a full fade on pointer exit without restarting the six-second timer.
    if was_hovered and not cfg.reducedMotion then
        skip_until = math.max(skip_until, last_draw+SKIP_FADE)
    end
    local left = skip_until-last_draw
    if left > 0 then return target, cfg.reducedMotion and 1 or math.min(1, left/SKIP_FADE) end
end
local cursor_visible
mp.observe_property('display-fps', 'number', function(_, hz)
    frame = 1/math.min(240, hz and hz > 0 and hz or 60)
    S.dirty = true
end)
mp.observe_property('osd-dimensions', 'native', function() S.dirty = true end)
function M.draw()
    last_draw = now()
    if not S.ready then return end
    animating = false
    if not measure() then S.dirty = false; return end
    if M.moved then
        M.moved = false
        if S.drag then S.drag.update(false)
        elseif W.mouse_in then point() end
    end
    S.dirty = false
    local card = S.card
    -- Not while this person is still writing.
    if card and card.till and chat.on then card.till = math.max(card.till, now()+3) end
    if card and card.till and now() >= card.till then card.till = nil; return episode.go_next() end
    if S.undo and now() > S.undo.till then S.undo = nil end
    -- A pointer parked on the pause button must not keep the frame covered.
    if W.hovered and not S.pause and S.last ~= -math.huge then S.last = now() end
    D.data, W.hits, W.panel, W.hovered = {}, {}, nil, false
    people.start()
    local w, h = D.w, D.h
    local modal = card and card.kind ~= 'fluid'
    local pinned = S.panel ~= nil or S.drag ~= nil or S.focus ~= nil or modal
    local remaining = cfg.hide-(now()-S.last)
    local active = pinned or remaining > 0
    local visible = not modal and not S.floating and not chat.line() and active
    M.visible = visible
    if chat.frame() then room.unread = 0 end
    local skip_x, skip_y = chat.edge(30)-SKIP_WIDTH, h-(T.skin.bar and 156 or 140)
    local skip, opacity = skip_prompt(card or S.panel or S.floating or room.denied(), skip_x, skip_y)
    local pointing = S.pointed and now()-S.pointed < cfg.hide
    local interactive = active or card ~= nil or skip_hovered or pointing
    if cursor_visible ~= interactive then
        mp.set_property('cursor-autohide', interactive and 'no' or 'always')
        cursor_visible = interactive
    end
    image.controls(interactive or chat.on or S.moving or floats.moving())
    lift_subtitles(visible)
    local bar_opacity = 1
    if visible then
        if not cfg.reducedMotion and not pinned then
            animating = remaining <= BAR_FADE + 1/30
            local fraction = math.min(1, remaining/BAR_FADE)
            bar_opacity = fraction*fraction*(3-2*fraction)
            D.opacity = bar_opacity
        end
        shade()
        T.with(T.over, function()
            W.icon('bar:quit', 42, 40, G.back, S.quit, t('actions.quit'), 20)
            local reserve = S.panel and 630 or (S.fullscreen and 255 or 360)
            if cfg.private then reserve = reserve+120 end
            if room.on and not S.panel and not card then reserve = reserve+company.people(w-(S.fullscreen and 28 or 164)) end
            D.pair(72, 39, B.fit(session.title, math.max(8, math.floor((w-reserve)/11)))..'   ', 22, session.label..(cfg.private and '    '..t('window.noHistory') or ''), 17, 'FFFFFF', 'C4C4CE')
            if not S.fullscreen and not S.panel and not card then
                W.icon('window:minimize', w-132, 40, G.minimize, window.minimize, t('window.minimize'), 14)
                W.icon('window:maximize', w-86, 40, G.maximize, window.maximize, t('window.maximize'), 14)
                W.icon('window:close', w-40, 40, G.close, S.quit, t('window.close'), 15)
            end
        end)
        bar.draw()
        D.opacity = 1
    else thumbs.hide() end
    if S.floating and not card then floating(active) end
    if S.fps and not modal then
        fps.draw(12, visible and 72 or S.floating and active and 56 or 12)
    end
    if skip then
        D.opacity = opacity
        T.with(T.over, function()
            if S.undo then
                local action, media = S.undo.action, S.undo.media
                local label = t(action and 'room.undo' or 'marks.undo')
                local undo = action and function() room.undo(action, media) end or marks.undo
                W.button('bar:undo', skip_x, skip_y, SKIP_WIDTH, SKIP_HEIGHT, label, undo, {fill='1B1B21', highlight=true, size=16, icon=G.undo, width=150})
            else
                W.button('bar:intro', skip_x, skip_y, SKIP_WIDTH, SKIP_HEIGHT, skip.kind.skip, marks.skip, {fill='1B1B21', highlight=true, size=16, icon=G.next, width=skip.kind.width})
            end
        end)
    end
    D.opacity = bar_opacity
    bar.hint(visible and not card and not S.panel, skip)
    D.opacity = 1
    if room.on then animating = company.behind(visible, active, skip) or animating end
    if S.panel then
        -- The bar remains clickable while keyboard navigation stays inside the panel.
        for _, b in ipairs(W.hits) do b.under = true end
        if not cfg.reducedMotion and S.opened_at then
            local elapsed = now()-S.opened_at
            animating = animating or elapsed < 0.16
            D.opacity = math.min(1, elapsed/0.14)
        end
        panels.draw()
        D.opacity = 1
    end
    if card then
        -- It darkens what is behind, except the photos.
        if modal then W.hits = {}; people.start() end
        cards[card.kind]()
    end
    local free
    if S.toast then
        if now() > S.toast.till then S.toast = nil
        else
            local _, y = W.pill(S.toast.text, 28)
            free = y+44
        end
    end
    local loading = timeline.waiting()
    if not (room.on and company.front(visible, loading, free)) and loading and not (card and card.kind=='power') then
        local percent = S.starved and mp.get_property_number('cache-buffering-state', 0)
        W.pill(t(percent and 'time.waitingAt' or 'time.waiting', {n=percent}), h/2-19, G.clock)
    end
    if S.focus then
        local found = false
        for _, b in ipairs(W.hits) do if b.id == S.focus then found = true end end
        if not found and not S.drag then S.focus = nil end
    end
    area('candy-head', visible and not S.fullscreen and not modal, 0, 0, w, 76)
    -- Include gaps between buttons in the hover area.
    W.hovered = active and (W.hovered or (visible and W.mouse_in and W.my >= h-BAR_HEIGHT))
    area('candy-bar', visible and not modal, 0, h-BAR_HEIGHT, w, BAR_HEIGHT)
    if modal or S.floating then area('candy-panel', true, 0, 0, w, h)
    elseif S.panel or card then area('candy-panel', true, w-450, 0, 450, h)
    elseif skip then area('candy-panel', true, skip_x, skip_y, SKIP_WIDTH, SKIP_HEIGHT)
    else area('candy-panel', false) end
    if room.on then
        S.moving = S.dirty or animating
        local f = chat.frame()
        area('candy-chatbox', f, f and f.x, f and f.y, f and f.w, f and f.h)
        for name, b in pairs(company.zones) do area('candy-'..name, b, b and b[1], b and b[2], b and b[3], b and b[4]) end
    end
    people.place()
    overlay.res_x, overlay.res_y = w, h
    local text = table.concat(D.data, '\n')
    if text ~= shown or shown_w ~= w or shown_h ~= h then
        shown, shown_w, shown_h = text, w, h
        overlay.data = text
        if text == '' then overlay:remove() else overlay:update() end
    end
end
-- Coalesce input between frames, bringing the next redraw forward when needed.
local timer, deadline
local function refresh()
    timer = nil
    M.draw()
end
mp.register_idle(function()
    if not S.ready then return end
    local at = now()
    local delay = 0.25
    if S.dirty or animating then
        delay = frame
    elseif M.visible or S.floating or S.card or S.toast or S.undo or timeline.pending() or (room.on and company.lively()) then
        delay = 1/30
    end
    -- Wake for the fade even when the toolbar is hidden and draws are infrequent.
    if not skip_hovered and skip_until and skip_until > last_draw then
        local fade_at = skip_until-(cfg.reducedMotion and 0 or SKIP_FADE)
        delay = math.min(delay, math.max(frame, fade_at-last_draw))
    end
    local due = last_draw+delay
    if timer and deadline <= due then return end
    if timer then timer:kill() end
    deadline = due
    timer = mp.add_timeout(math.max(0, due-at), refresh)
end)
return M
