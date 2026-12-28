-- Botones, casillas y paneles de filas. Cada uno declara su zona activa y cómo se lee en voz alta.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local G = T.G
local t = B.t
local W = {hits={}, mx=0, my=0, mouse_in=false}

-- Zona activa. Devuelve si está bajo el puntero o tiene el foco del teclado.
function W.hit(id, x, y, a, b, fn, name, slide)
    W.hits[#W.hits+1] = {id=id, x=x, y=y, w=a, h=b, fn=fn, name=name, slide=slide}
    local hover = W.mouse_in and W.mx >= x and W.mx <= x+a and W.my >= y and W.my <= y+b
    if hover then W.hovered = true end
    return hover, S.focus == id
end
function W.ring(x, y, a, b, r) D.rounded(x-3, y-3, a+6, b+6, r+3, T.C.fg, 255, T.C.fg, 2) end
function W.button(id, x, y, a, b, text, fn, style)
    style = style or {}
    local C = T.C
    local hover, focused = W.hit(id, x, y, a, b, fn, style.name or text)
    local color = style.color or C.fg
    if style.fill then D.rounded(x, y, a, b, 7, style.fill, hover and 24 or 0)
    elseif hover then D.rounded(x, y, a, b, 7, C.accent, 195) end
    if focused then W.ring(x, y, a, b, 7) end
    local size = style.size or 17
    if style.icon and text ~= '' then
        if style.width then
            -- `width` es lo que ocupa en español. Un texto más corto se centra según sus letras.
            local left = x+a/2-math.min(style.width, size+12+B.length(text)*size*0.461)/2
            D.glyph(left, y+b/2+1, style.icon, size+1, style.icon_color or color, 4)
            D.label(left+size+12, y+b/2, text, size, color, 4)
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
function W.checkbox(id, x, y, a, text, on, fn)
    local C = T.C
    local hover, focused = W.hit(id, x, y-17, a, 34, fn, t(on and 'states.on' or 'states.off', {name=text}))
    D.rounded(x+4, y-10, 20, 20, 5, on and C.accent or C.panel, 0, on and C.accent or C.dim)
    if on then D.glyph(x+14, y+1, G.check, 14, C.on) end
    D.label(x+36, y, text, 17, hover and C.accent or C.fg, 4, T.TEXT)
    if focused then W.ring(x, y-17, a, 34, 6) end
end
function W.box(x, y, a, b)
    if S.panel then W.panel = {x=x, y=y, w=a, h=b} end
    for i = 3, 1, -1 do
        D.rounded(x-i*3, y+5-i*2, a+i*6, b+i*5, 14+i*3, '000000', 231)
    end
    D.rounded(x, y, a, b, 14, T.C.panel, 2, T.C.edge)
end
function W.header(x, y, a, title, close)
    if S.parent then
        W.button('panel:back', x+12, y+13, 36, 36, '', S.parent, {icon=G.back, size=13, name=t('panel.back')})
    end
    D.label(x+(S.parent and 56 or 24), y+31, title, S.parent and 20 or 22, T.C.fg, 4)
    W.button('panel:close', x+a-52, y+13, 36, 36, '', close, {icon=G.close, size=12, color=T.C.dim, name=t('panel.close')})
end

-- Panel de filas con desplazamiento. Cada fila tiene alto propio.
-- `top` es una zona fija bajo el título.
function W.list(a, title, rows, close, foot, top)
    local C, w, h = T.C, D.w, D.h
    local total = 0
    for _, r in ipairs(rows) do total = total+r.h end
    local high = 62+(top and top.h or 0)
    local limit = h-118-(C.bar and 20 or 0)-high-(foot and 50 or 12)
    local x, y = w-a-28, 26
    if not B.cfg.reducedMotion and S.opened_at then
        x = x + 14*math.max(0, 1-(B.now()-S.opened_at)/0.16)^2
    end
    local visible, count, skip = 0, 0, 0
    if total > limit then
        -- La fila con el foco del teclado siempre queda a la vista
        for i, r in ipairs(rows) do
            if S.focus and (r.id == S.focus or (r.within and S.focus:find(r.within, 1, true) == 1)) and S.follow ~= S.focus then
                if i <= S.scroll then S.scroll = i-1 end
                local sum = 0
                for j = S.scroll+1, i do sum = sum+rows[j].h end
                while sum > limit and S.scroll < i-1 do S.scroll = S.scroll+1; sum = sum-rows[S.scroll].h end
            end
        end
        S.follow = S.focus
        local tail, sum = #rows, 0
        while tail > 0 and sum+rows[tail].h <= limit do sum = sum+rows[tail].h; tail = tail-1 end
        S.scroll = math.max(0, math.min(S.scroll, tail))
        skip = S.scroll
    else S.scroll = 0 end
    for i = skip+1, #rows do
        if visible+rows[i].h > limit then break end
        visible = visible+rows[i].h
        count = count+1
    end
    W.box(x, y, a, high+visible+(foot and 50 or 12))
    W.header(x, y, a, title, close)
    if top then top.draw(x, y+56, a) end
    local cy = y+high-4
    for i = skip+1, skip+count do
        local r, from = rows[i], #W.hits
        -- Una separación al final se juntaría con el borde
        if r ~= W.divider or i < skip+count then r.draw(x, cy, a, r) end
        for j = from+1, #W.hits do W.hits[j].order = i+(j-from)/10 end
        cy = cy+r.h
    end
    if total > limit then
        local track = visible-8
        D.rounded(x+a-9, y+high, 3, track, 1.5, C.edge)
        D.rounded(x+a-9, y+high+track*skip/#rows, 3, track*count/#rows, 1.5, C.dim)
    end
    -- Las filas ocultas siguen disponibles para el teclado
    for i, r in ipairs(rows) do
        if i <= skip or i > skip+count then
            if r.id then
                W.hits[#W.hits+1] = {id=r.id, x=-1, y=0, w=0, h=0, fn=r.fn, name=r.name, order=i+0.1}
            elseif r.controls then
                for j, button in ipairs(r.controls) do
                    W.hits[#W.hits+1] = {id=button.id, x=-1, y=0, w=0, h=0, fn=button.fn, name=button.name, order=i+j/10}
                end
            end
        end
    end
    if foot then
        D.rect(x+24, cy+3, a-48, 1, C.edge)
        foot(x, cy+27, a)
    end
end
local function ground(x, y, a, b, on, hover, focused)
    if on then D.rounded(x, y, a, b, 7, T.C.accent, 205)
    elseif hover then D.rounded(x, y, a, b, 7, T.C.fg, 232) end
    if focused then W.ring(x, y, a, b, 7) end
end
function W.row(id, text, fn, o)
    o = o or {}
    local name = o.switch and t(o.on and 'states.on' or 'states.off', {name=text}) or o.on and t('states.selected', {name=text}) or text
    if o.note then name = name..', '..o.note end
    return {id=id, h=o.h or 34, fn=fn, name=name, within=o.within, draw=function(x, y, a, r)
        local C = T.C
        -- Los botones propios de la fila van a la derecha
        local room = o.buttons and #o.buttons*34+8 or 0
        local hover, focused = W.hit(id, x+12, y, a-28-room, r.h-2, fn, name)
        ground(x+12, y, a-28, r.h-2, o.on, hover, focused)
        local left = x+24
        if o.icon then D.glyph(left, y+r.h/2, o.icon, 18, o.on and C.accent or C.dim, 4); left = left+36 end
        local ty = o.note and y+15 or y+r.h/2-1
        local max = a-46-(left-x)-room
        D.label(left, ty, B.fit(text, math.floor((max-(o.on and 20 or 0))/7.6)), 17, o.on and C.accent or C.fg, 4, o.on and T.BOLD or T.TEXT)
        if o.note then D.label(left, y+34, B.fit(o.note, math.floor(max/6.4)), 14, C.dim, 4, T.TEXT) end
        for i, b in ipairs(o.buttons or {}) do
            W.button(id..':'..i, x+a-16-room+(i-1)*34, y+(r.h-34)/2, 32, 32, '', b.fn, {icon=b.icon, size=b.size or 11, color=C.dim, name=b.name})
        end
        if o.on and not o.buttons then D.glyph(x+a-34, y+r.h/2, G.check, 15, C.accent)
        elseif o.arrow then D.glyph(x+a-34, y+r.h/2, G.right, 12, C.dim) end
    end}
end
function W.section(text, code, note)
    return {h=34, draw=function(x, y, a)
        D.glyph(x+24, y+17, code, 17, T.C.dim, 4)
        D.label(x+52, y+16, text, 16, T.C.dim, 4)
        if note then D.label(x+a-24, y+16, note, 14, T.C.dim, 6, T.TEXT) end
    end}
end
W.divider = {h=15, draw=function(x, y, a) D.rect(x+24, y+7, a-48, 1, T.C.edge) end}
-- Dato que solo se lee. Con identificador también se recorre con el teclado.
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
-- Un valor con botones para bajarlo y subirlo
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
-- Un valor de una lista, con botones para pasar al anterior y al siguiente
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
