-- The conversation, beside the video. While the person writes, the keyboard is only for the text.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local E = require 'emoji'
local room = require 'room'
local people = require 'people'
local speech = require 'speech'
local G, cfg, now, t = T.G, B.cfg, B.now, B.t
local M = {on=false, shown=false} -- Whether it is being written in, and whether it is open
local SECTION, OPENING, LIMIT = 'candy-typing', 'candy-talk', 300
local WIDTH, BESIDE = 340, 352 -- What the chat takes, and what a card needs next to it
local chars, at, first, edited = {}, 0, 1, 0
local box
local above = {} -- Areas of the mouse that keep working while the person writes

-- If the episode changes, the next player goes on with what was being written. An empty text only opens the chat.
local function changed()
    S.draft = M.on and table.concat(chars) or M.shown and '' or nil
    edited, S.dirty = now(), true
end
local function insert(text)
    -- A copied text can have several lines, and the ones that don't fit are not worth reading.
    for _, c in ipairs(B.chars((text:sub(1, 4*LIMIT+8):gsub('%c+', ' ')))) do
        local lead = c:byte()
        local whole = #c == (lead < 128 and 1 or lead < 224 and 2 or lead < 240 and 3 or 4)
        if whole and #chars < LIMIT then
            at = at+1
            table.insert(chars, at, c)
        end
    end
    changed()
end
local function move(to)
    at = math.max(0, math.min(#chars, to))
    changed()
end
local function erase()
    if at == 0 then return end
    table.remove(chars, at)
    move(at-1)
end
local function erase_word()
    while at > 0 and chars[at] == ' ' do erase() end
    while at > 0 and chars[at] ~= ' ' do erase() end
end

-- Where the conversation goes. Nothing if there is no room for it, and then only the line to write is left.
function M.frame()
    local card = S.card
    if not M.shown or not room.on or S.floating or S.panel or (card and card.kind == 'stopped') then return end
    local a = math.min(WIDTH, math.floor(D.w*0.46))
    local x, y = D.w-a-20, 76
    if card and x < BESIDE then return end
    local under = card and card.kind ~= 'fluid' and D.w >= 1120 and 34 or T.skin.bar and 114 or 104
    return {x=x, y=y, w=a, h=D.h-y-under}
end
-- Where the things that share its side have to end.
function M.edge(margin)
    local f = M.frame()
    return f and f.x-14 or D.w-margin
end
function M.line() return M.on and not M.frame() end
function M.over()
    return box ~= nil and W.over(box.x, box.y, box.w, box.h)
end

local editing -- The key whose reaction is being chosen
-- Go back to the video. The conversation and what was written stay there.
function M.rest()
    if not M.on then return end
    M.on = false
    mp.input_disable_section(SECTION)
    changed()
end
function M.close()
    M.shown = false
    editing = nil
    M.rest()
    changed()
end
local function submit()
    local text = table.concat(chars):gsub('^%s+', ''):gsub('%s+$', '')
    if text == '' then
        chars, at, first = {}, 0, 1
        return M.rest()
    end
    if not room.say(text) then return end
    chars, at, first = {}, 0, 1
    if M.frame() then changed() else M.rest() end
end

local scroll = {to=0, at=0, last=0, fresh=0} -- Distance from the last message, where it is now and when
function M.wheel(dir)
    if not M.frame() or not M.over() then return false end
    scroll.to = scroll.to+dir*70
    S.dirty = true
    return true
end

-- `others` are the keys that still work while writing, and `areas` the parts of the screen that take clicks.
function M.bind(key, open, others, areas)
    above = areas
    local keys = {ENTER=submit, KP_ENTER=submit, ESC=M.close, BS=erase, ['Shift+BS']=erase, ['Ctrl+BS']=erase_word,
        DEL=function() if chars[at+1] then table.remove(chars, at+1); changed() end end,
        LEFT=function() move(at-1) end, RIGHT=function() move(at+1) end, HOME=function() move(0) end, END=function() move(#chars) end,
        ['Ctrl+v']=function() insert(mp.get_property('clipboard/text') or '') end,
        -- A click on the video only leaves the text. Stopping everybody for that would be a surprise.
        MBTN_LEFT=function()
            require('screen').pointer()
            if not M.over() then M.rest() end
        end, CLOSE_WIN=S.quit}
    keys['Shift+INS'] = keys['Ctrl+v']
    -- These don't arrive as text.
    local pad = {KP_ADD='+', KP_SUBTRACT='-', KP_MULTIPLY='*', KP_DIVIDE='/', KP_DEC=t('decimal'), ['Shift+SPACE']=' '}
    for i = 0, 9 do pad['KP'..i] = tostring(i) end
    for name, text in pairs(pad) do keys[name] = function() insert(text) end end
    for name, fn in pairs(others) do keys[name] = fn end
    local script = mp.get_script_name()
    local lines = {'ANY_UNICODE script-binding '..script..'/candy-typed'}
    for name, fn in pairs(keys) do
        mp.add_key_binding(nil, 'candy-typing-'..name, function()
            fn()
            if name ~= 'MOUSE_MOVE' then require('screen').draw() end
        end, {repeatable=true})
        lines[#lines+1] = name..' script-binding '..script..'/candy-typing-'..name
    end
    mp.add_key_binding(nil, 'candy-typed', function(e)
        if not M.on or e.event == 'up' or not e.key_text then return end
        insert(e.key_text)
        require('screen').draw()
    end, {repeatable=true, complex=true})
    mp.input_define_section(SECTION, table.concat(lines, '\n'), 'force')
    if not key or key == '' then return end
    -- mpv takes the keyboard by itself. Waiting for this script would turn a fast first letter into a shortcut.
    mp.add_key_binding(nil, 'candy-chat', function()
        open()
        if not M.on then mp.input_disable_section(SECTION) end
    end)
    mp.input_define_section(OPENING, key..' enable-section '..SECTION..' exclusive; script-binding '..script..'/candy-chat', 'force')
    mp.input_enable_section(OPENING)
end
function M.show()
    if S.panel then require('panels').close() end
    if not room.on or M.shown then return end
    M.shown, M.since, scroll.to, scroll.at = true, now(), 0, 0
    changed()
end
function M.open()
    if not room.on or M.on then return end
    M.show()
    M.on, S.focus = true, nil
    -- Nothing below receives a key: a space writes a space and doesn't pause for everybody.
    mp.input_enable_section(SECTION, 'exclusive')
    for _, name in ipairs(above) do mp.enable_key_bindings(name) end
    speech.tell(t('room.write'))
    changed()
end
function M.toggle() if M.frame() then M.close() else M.shown = false; M.open() end end
-- As it was in the previous player.
function M.resume(text)
    if text == '' then return M.show() end
    insert(text)
    M.open()
end

local SIZE = 17
local function width(from, to)
    return to < from and 0 or D.advance(table.concat(chars, '', from, to), SIZE, T.TEXT)
end
local laid
-- Keep the cursor in view when the text is longer than the line.
local function lay_line(space)
    local key = table.concat({at, space, table.concat(chars)}, ' ')
    if laid and laid.key == key then return laid end
    if at < first then first = math.max(1, at) end
    local low, high = first, at+1
    while low < high do
        local mid = math.floor((low+high)/2)
        if width(mid, at) <= space then high = mid else low = mid+1 end
    end
    first = low
    if width(1, #chars) <= space then first = 1 end
    laid = {key=key, text=table.concat(chars, '', first), cursor=width(first, at)}
    return laid
end
local function field(x, y, a, b)
    local C = T.C
    local right = x+a-12
    local sending = M.on and #chars > 0
    W.hit('chat:field', x, y, sending and a-b or a, b, M.open, t('room.write'))
    D.rounded(x, y, a, b, b/2, C.soft, 0, M.on and C.accent or C.edge, M.on and 1.5 or 1)
    if S.focus == 'chat:field' then W.ring(x, y, a, b, b/2) end
    if sending then
        local hover = W.hit('chat:send', x+a-b, y, b, b, submit, t('room.send'))
        D.rounded(x+a-b+5, y+5, b-10, b-10, b/2, hover and C.fg or C.accent)
        D.glyph(x+a-b/2+1, y+b/2, G.send, 17, hover and C.panel or C.on)
        right = x+a-b-4
    elseif not M.on then
        local key = cfg.keys.chat
        if key and key ~= '' then
            local cap = B.keyname(key)
            local wide = math.max(24, D.advance(cap, 13)+14)
            D.rounded(x+a-wide-9, y+b/2-11, wide, 22, 6, C.panel, 0, C.edge)
            D.label(x+a-wide/2-9, y+b/2-1, cap, 13, C.dim)
            right = x+a-wide-16
        end
    end
    if #chars >= LIMIT-40 then
        local left = tostring(LIMIT-#chars)
        D.label(right-2, y+b/2-1, left, 13, left == '0' and C.accent or C.dim, 6, T.TEXT)
        right = right-34
    end
    local left, mid = x+18, y+b/2-1
    if #chars == 0 then D.label(left+(M.on and 4 or 0), mid, t('room.hint'), SIZE, C.dim, 4, T.TEXT)
    else
        local line = lay_line(math.floor(right-left-4))
        local before = D.clip
        D.clip = string.format('{\\clip(%d,%d,%d,%d)}', math.floor(left-2), math.floor(y), math.ceil(right), math.ceil(y+b))
        D.label(left, mid, line.text, SIZE, M.on and C.fg or C.dim, 4, T.TEXT)
        D.clip = before
    end
    -- It blinks once the person stops writing.
    if M.on and (cfg.reducedMotion or (now()-edited)%1.06 < 0.6) then
        D.rect(left+(#chars > 0 and lay_line(math.floor(right-left-4)).cursor or 0), y+b/2-10, 1.6, 20, C.accent)
    end
end

local tapped = {}
local function reactions(x, y, a, b)
    local C, wide = T.C, a/#room.KINDS
    if editing then D.rounded(x+(editing-1)*wide+2, y, wide-4, b, 10, C.soft, 0, C.accent, 2) end
    for i, kind in ipairs(room.KINDS) do
        local id, left = 'chat:react-'..kind, x+(i-1)*wide
        local key = 'room.react.'..kind
        local hover, focused = W.hit(id, left, y, wide, b, function()
            if editing then editing, S.dirty = i, true; return end
            tapped[kind] = now()
            room.react(kind)
        end, t(key)..', '..i)
        if hover and editing ~= i then D.rounded(left+2, y, wide-4, b, 10, C.soft) end
        if focused then W.ring(left+2, y, wide-4, b, 10) end
        local since = tapped[kind] and now()-tapped[kind] or 9
        local o, size = {}, hover and 29 or 25
        if not cfg.reducedMotion then
            if since < 0.5 then
                local k = 1-math.exp(-8*since)*math.cos(20*since)*0.45
                o.sx, o.sy, S.dirty = k, k, true
            end
            if hover then
                o.angle = 9*math.sin(now()*9)
                S.dirty = true
            end
        end
        E.draw(D.put, kind, left+wide/2, y+b/2, size, o)
        -- While writing, the numbers are only numbers.
        if editing or not M.on and room.free(tostring(i)) then D.label(left+wide-9, y+b-8, tostring(i), 11, C.dim) end
    end
end

-- All of them, in place of the conversation.
local function choices(x, y, a, b)
    local C = T.C
    D.label(x+a/2, y+14, t('room.pickReaction', {n=editing}), 15, C.fg)
    local columns = b < 200 and 10 or 6
    local wide, high = a/columns, math.min(50, (b-32)/math.ceil(#E.ALL/columns))
    for i, kind in ipairs(E.ALL) do
        local left, top = x+(i-1)%columns*wide, y+30+math.floor((i-1)/columns)*high
        local key = 'room.react.'..kind
        local hover, focused = W.hit('chat:pick-'..kind, left, top, wide, high, function() room.put(editing, kind) end, t(key))
        if hover then D.rounded(left+2, top+1, wide-4, high-2, 9, C.soft) end
        if focused then W.ring(left+2, top+1, wide-4, high-2, 9) end
        E.draw(D.put, kind, left+wide/2, top+high/2, math.min(28, high-6)*(hover and 1.12 or 1), {alpha=B.contains(room.KINDS, kind) and 0.35 or 1})
    end
end

-- The height of each message, with its lines as libass measures them.
local LINE, GROUP = 21, 180
local function lay(list, wide)
    local total, before = 0, nil
    for _, m in ipairs(list) do
        local cont = m.text ~= nil and before ~= nil and before.text ~= nil and before.from == m.from and m.stamp-before.stamp < GROUP
        if m.wide ~= wide or m.cont ~= cont then
            m.wide, m.cont = wide, cont
            if m.note then
                m.parts = people.wrap(m.note, 13, wide, 2)
                m.high = #m.parts*17+14
            elseif m.react then m.high = 31
            else
                m.parts = people.wrap(m.text, 16, wide-40, 14)
                m.high = #m.parts*LINE+(cont and 3 or 32)
            end
        end
        total, before = total+m.high, m
    end
    return total
end
local function message(m, x, y, a)
    local C = T.C
    if m.note then
        for i, line in ipairs(m.parts) do D.label(x+a/2, y+16+(i-1)*17, line, 13, C.dim, 5, T.TEXT) end
        return
    end
    local name = m.mine and t('room.self') or m.name
    if m.react then
        local since, pop = now()-m.at, 1
        if not cfg.reducedMotion and since < 0.45 then pop, S.dirty = 1-math.exp(-9*since)*math.cos(17*since)*0.4, true end
        E.draw(D.put, m.react, x+14, y+18, 23, {sx=pop, sy=pop})
        D.label(x+40, y+17, name, 14, people.tone(m.color, C.panel), 4)
        if m.times > 1 then D.label(x+40+D.advance(name, 14)+8, y+17, '×'..m.times, 14, C.dim, 4) end
        return
    end
    if not m.cont then
        people.face(x+14, y+27, 28, m)
        D.label(x+40, y+20, name, 15, people.tone(m.color, C.panel), 4)
        D.label(x+40+D.advance(name, 15)+8, y+20.5, os.date('%H:%M', m.stamp), 12, C.dim, 4, T.TEXT)
        y = y+29
    else y = y+2 end
    for i, line in ipairs(m.parts) do D.label(x+40, y+10+(i-1)*LINE, line, 16, C.fg, 4, T.TEXT) end
end
local function empty(x, y, a, b)
    local C, mid = T.C, x+a/2
    local alone = #room.people < 2
    local top = y+b/2-(alone and b > 190 and 62 or 20)
    if b > 110 then
        E.draw(D.put, alone and 'wow' or 'heart', mid, top, 38)
        top = top+42
    end
    D.label(mid, top, t(alone and 'room.alone' or 'room.empty'), 16, C.fg)
    if not alone or b < 170 then return end
    D.label(mid, top+24, t('room.aloneHint'), 14, C.dim, 5, T.TEXT)
    local code = room.view and room.view.code or ''
    if code == '' then return end
    local wide = math.min(a, D.advance(code, 16)+62)
    W.button('chat:copy', mid-wide/2, top+44, wide, 38, code, room.invite, {fill=C.soft, icon=G.copy, size=16, width=wide-24, name=t('room.copy')})
end
local known = 0
local function log(x, y, a, b, entering)
    local list = room.messages
    if #list == 0 then known = 0; return empty(x, y, a, b) end
    local total = lay(list, a)+10
    local last, moment = list[#list], now()
    local far = math.max(0, total-b)
    -- What arrives moves the rest up, unless the person is reading something from before.
    if known ~= last then
        if scroll.to > 4 and not last.mine then
            local i = #list
            while i > 0 and list[i] ~= known do
                scroll.to, scroll.at, scroll.fresh = scroll.to+list[i].high, scroll.at+list[i].high, scroll.fresh+1
                i = i-1
            end
        else
            if last.mine then scroll.to = 0 end
            if not entering and not cfg.reducedMotion then scroll.at = scroll.at+last.high end
        end
        known = last
    end
    scroll.to = math.max(0, math.min(far, scroll.to))
    if scroll.to < 4 then scroll.fresh = 0 end
    if cfg.reducedMotion then scroll.at = scroll.to end
    scroll.at = scroll.at+(scroll.to-scroll.at)*(1-math.exp(-16*math.min(0.1, moment-scroll.last)))
    scroll.last = moment
    if math.abs(scroll.to-scroll.at) < 0.4 then scroll.at = scroll.to else S.dirty = true end
    local before = D.clip
    D.clip = string.format('{\\clip(%d,%d,%d,%d)}', math.floor(x-8), math.floor(y), math.ceil(x+a+8), math.floor(y+b))
    local cy = y+b-10+scroll.at
    for i = #list, 1, -1 do
        local m = list[i]
        cy = cy-m.high
        if cy < y+b and cy+m.high > y then message(m, x, cy, a) end
        if cy < y then break end
    end
    D.clip = before
    if far > 0 then
        local thumb = math.max(24, b*b/total)
        D.rounded(x+a+7, y+(b-thumb)*(1-math.max(0, math.min(far, scroll.at))/far), 3, thumb, 1.5, T.C.dim, 130)
    end
    if scroll.fresh > 0 then
        local text = t('room.fresh', {n=scroll.fresh})
        local wide = D.advance(text, 14)+52
        W.button('chat:fresh', x+(a-wide)/2, y+b-38, wide, 32, text, function() scroll.to = 0 end,
            {size=14, fill=T.C.accent, color=T.C.on, icon=G.down, width=wide-20})
    end
end
local function names()
    local list = {}
    for _, p in ipairs(room.people) do
        if p.here then list[#list+1] = p == room.me and t('room.self') or p.name end
    end
    return table.concat(list, ', ')
end
function M.draw()
    box = nil
    if not room.on then return end
    local f, C = M.frame(), T.C
    if not f then
        if not M.on then return end
        T.with(T.over, function()
            local a = math.min(680, D.w-32)
            box = {x=(D.w-a)/2, y=D.h-(S.floating and 54 or 64), w=a, h=44}
            D.rounded(box.x-5, box.y-1, a+10, 52, 26, '000000', 190)
            field(box.x, box.y, a, 44)
        end)
        return
    end
    box = f
    local x, y, a, b = f.x, f.y, f.w, f.h
    local share = cfg.reducedMotion and 1 or math.min(1, (now()-(M.since or 0))/0.18)
    local entering = share < 1
    if entering then
        D.opacity, S.dirty = share, true
        y = y+12*(1-share)^2
    end
    -- A pointer on the conversation doesn't keep the controls in sight.
    local hovered = W.hovered
    W.sheet(x, y, a, b)
    local tall = b >= 330
    local head, foot = tall and 60 or 42, b >= 250 and 106 or 58
    D.label(x+18, y+(tall and 25 or 22), t('titles.chat'), tall and 19 or 17, C.fg, 4)
    local who = names()
    if tall then D.label(x+18, y+45, B.fit(who, math.floor((a-60)/6.2)), 13, C.dim, 4, T.TEXT) end
    W.button('chat:close', x+a-46, y+(tall and 11 or 5), 34, 34, '', M.close, {icon=G.close, size=14, color=C.dim, name=t('room.closeChat')})
    if foot <= 100 then editing = nil end
    if editing then choices(x+18, y+head, a-36, b-head-foot) else log(x+18, y+head, a-36, b-head-foot, entering) end
    D.rect(x+1, y+b-foot, a-2, 1, C.edge)
    if foot > 100 then
        reactions(x+10, y+b-foot+7, a-52, 42)
        W.button('chat:edit', x+a-42, y+b-foot+11, 32, 34, '', function() editing, S.dirty = not editing and 1 or nil, true end,
            {icon=editing and G.check or G.sliders, size=15, color=editing and C.accent or C.dim, name=t(editing and 'room.doneReactions' or 'room.changeReactions')})
    end
    field(x+12, y+b-50, a-24, 40)
    D.opacity, W.hovered = 1, hovered
end
room.finally(function()
    local writing = M.on
    chars, at, first = {}, 0, 1
    M.close()
    mp.input_disable_section(OPENING)
    if not writing then return end
    -- Nobody stops typing at once, and the next letters would be shortcuts.
    mp.input_enable_section(SECTION, 'exclusive')
    mp.add_timeout(2, function() mp.input_disable_section(SECTION) end)
end)
return M
