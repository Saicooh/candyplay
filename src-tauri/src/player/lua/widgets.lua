local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local G = T.G
local t = B.t
local W = {hits={}, mx=0, my=0, mouse_in=false}
local notices, measured = {}, 0
function W.pill(text, y, icon)
    if not notices[text] then
        if measured > 20 then notices, measured = {}, 0 end
        notices[text], measured = D.text_width(text, 17), measured+1
    end
    local a = notices[text]+28+(icon and 26 or 0)
    local mid = S.panel and math.max(a/2+12, (D.w-400)/2) or D.w/2
    -- Move long notices below the title and the FPS counter when a panel limits the available width.
    if y < 60 and mid-a/2 < 240 then y = y+(S.fps and 80 or 46) end
    D.rounded(mid-a/2, y, a, 38, 9, T.over.panel, 12)
    if icon then D.glyph(mid-a/2+18, y+20, icon, 17, 'FFFFFF', 4) end
    D.label(mid+(icon and 13 or 0), y+18, text, 17, 'FFFFFF')
    return mid, y
end

function W.over(x, y, a, b)
    return a > 0 and W.mouse_in and W.mx >= x and W.mx <= x+a and W.my >= y and W.my <= y+b
end
function W.hit(id, x, y, a, b, fn, name, slide)
    if W.clip_top then
        local bottom = math.min(y+b, W.clip_bottom)
        y = math.max(y, W.clip_top)
        b = math.max(0, bottom-y)
        if b == 0 then a = 0 end
    end
    W.hits[#W.hits+1] = {id=id, x=x, y=y, w=a, h=b, fn=fn, name=name, slide=slide}
    local hover = W.over(x, y, a, b)
    if hover then W.hovered = true end
    return hover, S.focus == id
end
function W.ring(x, y, a, b, r) D.rounded(x-3, y-3, a+6, b+6, r+3, T.C.fg, 255, T.C.fg, 2) end
-- Keep one measurement per button, even when its label changes during playback.
local button_labels = {}
local function label_width(id, text, size)
    local label = button_labels[id]
    if not label or label.text ~= text or label.size ~= size then
        -- Measure at 4x to reduce libass pixel rounding at small font sizes.
        label = {text=text, size=size, width=D.text_width(text, size*4)/4}
        button_labels[id] = label
    end
    return label.width
end
function W.button(id, x, y, a, b, text, fn, style)
    style = style or {}
    local C = T.C
    local hover, focused = W.hit(id, x, y, a, b, fn, style.name or text)
    local color = style.color or C.fg
    if style.highlight and (hover or focused) then
        D.rounded(x, y, a, b, 7, C.accent)
        color = C.on
    elseif style.fill then D.rounded(x, y, a, b, 7, style.fill, hover and 24 or 0)
    elseif hover then D.rounded(x, y, a, b, 8, C.fg, 218) end
    if focused then W.ring(x, y, a, b, 7) end
    local size = style.size or 17
    if style.icon and text ~= '' then
        if style.width then
            local width, icon = label_width(id, text, size), size+1
            local gap = math.max(0, math.min(7, style.width-icon-width))
            local mid = x+a/2
            D.glyph(mid-(width+gap)/2, y+b/2, style.icon, icon, style.icon_color or color)
            D.label(mid+(icon+gap)/2, y+b/2-1, text, size, color)
        else
            D.glyph(x+13, y+b/2+1, style.icon, size+1, style.icon_color or color, 4)
            D.label(x+42, y+b/2, text, size, color, 4)
        end
    elseif style.icon then D.glyph(x+a/2, y+b/2+1, style.icon, size+4, color)
    else D.label(x+a/2, y+b/2, text, size, color) end
end
function W.icon(id, x, y, code, fn, name, size, color)
    W.button(id, x-21, y-20, 42, 40, '', fn, {icon=code, size=(size or 21)-4, color=color, name=name})
end
local function switch(x, y, on)
    local C = T.C
    D.rounded(x, y-10, 36, 20, 10, on and C.accent or C.dim)
    D.rounded(x+(on and 19 or 3), y-7, 14, 14, 7, on and C.on or C.panel)
end
function W.checkbox(id, x, y, a, text, on, fn)
    local C = T.C
    local hover, focused = W.hit(id, x, y-17, a, 34, fn, t(on and 'states.on' or 'states.off', {name=text}))
    switch(x+4, y, on)
    D.label(x+52, y, text, 17, hover and C.accent or C.fg, 4, T.TEXT)
    if focused then W.ring(x, y-17, a, 34, 6) end
end
function W.box(x, y, a, b)
    if S.panel then W.panel, W.beside = {x=x, y=y, w=a, h=b}, x end
    W.sheet(x, y, a, b)
end
function W.sheet(x, y, a, b)
    D.rounded(x-5, y, a+10, b+12, 18, '000000', 226)
    D.rounded(x-2, y, a+4, b+5, 15, '000000', 215)
    D.rounded(x, y, a, b, 13, T.C.panel, 0, T.C.edge)
end
function W.header(x, y, a, title, close)
    if S.parent then
        W.button('panel:back', x+12, y+13, 36, 36, '', S.parent, {icon=G.back, size=16, name=t('panel.back')})
    end
    D.label(x+(S.parent and 56 or 24), y+31, title, S.parent and 21 or 23, T.C.fg, 4)
    W.button('panel:close', x+a-52, y+13, 36, 36, '', close, {icon=G.close, size=15, color=T.C.dim, name=t('panel.close')})
end

function W.list_height(foot, top)
    local room = D.h-118-(T.C.bar and 20 or 0)-62-(top and top.h or 0)-(foot and 50 or 12)
    local minimum = S.panel == 'doubt' and 100 or 80
    return room-math.min(W.caption_space or 0, math.max(0, room-minimum))
end
-- Keep keyboard navigation in rows, but interpolate the visible bounds in pixels.
local SCROLL_TIME = 0.18
local function scroll_bounds(first, last, height, total)
    local v = S.scroll_view
    if v and S.drag and S.drag.id == 'panel:scroll' then return v.first, v.last end
    if B.cfg.reducedMotion or not v or v.panel ~= S.panel or v.height ~= height or v.total ~= total then
        S.scroll_view = {panel=S.panel, height=height, total=total, first=first, last=last}
        return first, last
    end
    local now = B.now()
    local start, finish = v.first, v.last
    if v.at then
        local remaining = math.max(0, 1-(now-v.at)/SCROLL_TIME)^3
        start = start+(v.from-start)*remaining
        finish = finish+(v.to-finish)*remaining
        if remaining == 0 then v.at = nil end
    end
    if first ~= v.first or last ~= v.last then
        -- A new wheel tick continues from the current position without queuing animations.
        v.at, v.from, v.to = now, start, finish
        v.first, v.last = first, last
    end
    if v.at then S.dirty = true end
    return start, finish
end

-- The title, optional search field and footer stay fixed while the rows move.
function W.list(a, title, rows, close, foot, top)
    local C, w = T.C, D.w
    local high = 62+(top and top.h or 0)
    local limit = W.list_height(foot, top)
    -- Size the viewport once for the tallest group of complete rows that fits.
    local edges = {[0]=0}
    local visible, tail = 0, 0
    for i, r in ipairs(rows) do
        edges[i] = edges[i-1]+r.h
        while tail < i-1 and edges[i]-edges[tail] > limit do tail = tail+1 end
        visible = math.max(visible, edges[i]-edges[tail])
    end
    local total = edges[#rows]
    local x, y = w-a-28, 26
    if not B.cfg.reducedMotion and S.opened_at then
        x = x + 14*math.max(0, 1-(B.now()-S.opened_at)/0.16)^2
    end
    local first, last = 0, total
    if total > limit then
        S.scroll = math.max(0, math.min(S.scroll, tail))
        if S.focus and S.follow ~= S.focus then
            for i, r in ipairs(rows) do
                if r.id == S.focus or (r.within and S.focus:find(r.within, 1, true) == 1) then
                    S.scroll = math.min(S.scroll, i-1)
                    while S.scroll < i-1 and edges[i]-edges[S.scroll] > limit do S.scroll = S.scroll+1 end
                    break
                end
            end
        end
        S.follow = S.focus
        local bottom = S.scroll
        while bottom < #rows and edges[bottom+1]-edges[S.scroll] <= limit do bottom = bottom+1 end
        first, last = scroll_bounds(edges[S.scroll], edges[bottom], visible, total)
    else S.scroll, S.scroll_view = 0, nil end
    W.box(x, y, a, high+visible+(foot and 50 or 12))
    W.header(x, y, a, title, close)
    if top then top.draw(x, y+56, a) end
    local cy = y+high-4
    if S.scroll_view and (S.scroll_view.at or (S.drag and S.drag.id == 'panel:scroll')) then
        W.clip_top, W.clip_bottom = cy, cy+last-first
        D.clip = string.format('{\\clip(0,%d,%d,%d)}', cy, math.ceil(w), math.floor(W.clip_bottom+0.5))
    end
    for i, r in ipairs(rows) do
        if edges[i] > first and edges[i-1] < last then
            local from = #W.hits
            r.draw(x, cy+edges[i-1]-first, a, r)
            for j = from+1, #W.hits do W.hits[j].order = i+(j-from)/10 end
        else
            -- Zero-sized targets keep offscreen rows in the keyboard navigation order.
            if r.id then
                W.hits[#W.hits+1] = {id=r.id, x=-1, y=0, w=0, h=0, fn=r.fn, name=r.name, order=i+0.1}
            end
            if r.controls then
                for j, button in ipairs(r.controls) do
                    local order = i+(r.id and j+1 or j)/10
                    W.hits[#W.hits+1] = {id=button.id, x=-1, y=0, w=0, h=0, fn=button.fn, name=button.name, order=order}
                end
            end
        end
    end
    D.clip, W.clip_top, W.clip_bottom = nil, nil, nil
    if total > limit then
        local track, distance = visible-8, edges[tail]
        local thumb = math.max(16, track*(total-distance)/total)
        local travel = track-thumb
        local thumb_y = y+high+travel*first/distance
        local hover = W.hit('panel:scroll', x+a-15, y+high, 15, track, nil, nil,
            {y=y+high, h=travel, thumb_y=thumb_y, thumb=thumb, set=function(v)
                local pos, row = v*distance, 0
                while row < tail and pos > (edges[row]+edges[row+1])/2 do row = row+1 end
                S.scroll = row
                -- Track the pointer directly, including a release between frames.
                local v = S.scroll_view
                if v then v.first, v.last, v.at = pos, math.min(total, pos+visible), nil end
            end})
        local active = hover or (S.drag and S.drag.id == 'panel:scroll')
        D.rounded(x+a-10, thumb_y, active and 5 or 3, thumb, 3, C.dim, active and 0 or 90)
    end
    if foot then foot(x, cy+visible+27, a) end
end
local function ground(x, y, a, b, on, hover, focused)
    if on then D.rounded(x, y, a, b, 8, T.C.accent, hover and 202 or 224)
    elseif hover then D.rounded(x, y, a, b, 8, T.C.soft) end
    if focused then W.ring(x, y, a, b, 7) end
end
function W.row(id, text, fn, o)
    o = o or {}
    local name = o.switch and t(o.on and 'states.on' or 'states.off', {name=text}) or o.on and t('states.selected', {name=text}) or text
    if o.value then name = name..', '..o.value end
    if o.note then name = name..', '..o.note end
    for i, b in ipairs(o.buttons or {}) do b.id = b.id or id..':'..i end
    return {id=id, h=o.h or (D.h < 520 and 31 or 34), fn=fn, name=name, within=o.within, controls=o.buttons, draw=function(x, y, a, r)
        local C = T.C
        local room = o.buttons and #o.buttons*34+8 or 0
        local hover, focused = W.hit(id, x+12, y, a-28-room, r.h-2, fn, name)
        local selected = o.on and not o.switch
        ground(x+12, y, a-28, r.h-2, selected, hover, focused)
        local left, mid = x+24, y+r.h/2-1
        if o.portrait then o.portrait(left,mid); left=left+48 end
        if o.icon then
            D.glyph(left, mid, o.icon, 21, selected and C.accent or hover and C.fg or C.dim, 4)
            left = left+35
        end
        local right = x+a-28-room
        if o.switch then
            right = right-36
            switch(right, mid, o.on)
        elseif selected and not o.buttons then
            D.glyph(right-8, mid, G.check, 18, C.accent)
            right = right-20
        elseif o.arrow then
            D.glyph(right-6, mid, G.right, 16, C.dim)
            right = right-22
        end
        if o.value then
            D.label(right, mid, o.value, 16, C.dim, 6, T.TEXT)
            right = right-B.length(o.value)*8-8
        end
        local max = right-left-10
        D.label(left, o.note and y+15 or mid, B.fit(text, math.floor(max/7.6)), 18,
            selected and C.accent or C.fg, 4, selected and T.BOLD or T.TEXT)
        if o.note then D.label(left, y+34, B.fit(o.note, math.floor(max/6.4)), 14, C.dim, 4, T.TEXT) end
        for i, b in ipairs(o.buttons or {}) do
            W.button(b.id, x+a-16-room+(i-1)*34, y+(r.h-34)/2, 32, 32, '', b.fn, {icon=b.icon, size=b.size or 11, color=C.dim, name=b.name})
        end
    end}
end
function W.section(text, code, note)
    local height = D.h < 520 and 28 or 34
    return {h=height, draw=function(x, y, a)
        local mid = y+height/2
        D.glyph(x+24, mid, code, 19, T.C.dim, 4)
        D.label(x+52, mid-1, text, 16, T.C.dim, 4)
        if note then D.label(x+a-24, mid-1, note, 14, T.C.dim, 6, T.TEXT) end
    end}
end
W.gap = {h=10, draw=function() end}
function W.fact(name, value, id)
    return {h=30, id=id, fn=function() end, name=name..', '..value, draw=function(x, y, a, r)
        if r.id then
            local _, focused = W.hit(r.id, x+12, y-1, a-24, 28, r.fn, r.name)
            if focused then W.ring(x+14, y+1, a-28, 24, 6) end
        end
        D.label(x+24, y+14, name, 16, T.C.dim, 4, T.TEXT)
        D.label(x+a-24, y+14, B.cut(value, 34), 16, T.C.fg, 6)
    end}
end
function W.stepper(id, text, value, change, extra)
    local controls = {
        {id=id..':less', name=t('panel.less', {name=text}), fn=function() change(-1) end},
        {id=id..':more', name=t('panel.more', {name=text}), fn=function() change(1) end},
    }
    if extra then controls[3] = {id=id..':extra', name=extra.name, fn=extra.fn} end
    return {h=40, within=id..':', controls=controls, draw=function(x, y, a)
        local C = T.C
        D.label(x+24, y+19, text, 17, C.fg, 4, T.TEXT)
        local right = x+a-20-(extra and extra.w+8 or 0)
        W.button(controls[1].id, right-136, y+3, 32, 32, '', controls[1].fn, {icon=G.minus, size=9, fill=C.soft, name=controls[1].name})
        D.label(right-68, y+19, value, 16, C.fg)
        W.button(controls[2].id, right-32, y+3, 32, 32, '', controls[2].fn, {icon=G.add, size=9, fill=C.soft, name=controls[2].name})
        if extra then
            W.button(controls[3].id, right+8, y+3, extra.w, 32, extra.text, extra.fn, {size=14, fill=C.soft, name=extra.name})
        end
    end}
end
function W.choice(id, text, value, change)
    local controls = {
        {id=id..':less', name=t('panel.previous', {name=text, value=value}), fn=function() change(-1) end},
        {id=id..':more', name=t('panel.next', {name=text, value=value}), fn=function() change(1) end},
    }
    return {h=50, within=id..':', controls=controls, draw=function(x, y, a)
        D.label(x+24, y+15, text, 17, T.C.fg, 4, T.TEXT)
        D.label(x+24, y+34, value, 15, T.C.accent, 4)
        for i, icon in ipairs({G.left, G.right}) do
            W.button(controls[i].id, x+a-128+i*36, y+8, 32, 32, '', controls[i].fn, {icon=icon, size=9, fill=T.C.soft, name=controls[i].name})
        end
    end}
end
return W
