-- Tarjetas que esperan una respuesta: el siguiente episodio, un corte o el modo Fluido.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local W = require 'widgets'
local episode = require 'episode'
local G = T.G
local cards = {}

function cards.next()
    local C, card = T.C, S.card
    local up = episode.upcoming()
    if not up then S.card = nil; return end
    local gap = card.gap
    local a, b = 332, gap and 172 or 190
    local x, y = D.w-a-28, D.h-b-34
    local left = card.till and math.max(0, card.till-B.now())
    W.box(x, y, a, b)
    local what = up.queued and 'En la cola' or 'Siguiente episodio'
    local title = gap and up.gap or left and what..(up.queued and ', en ' or ' en ')..math.ceil(left)..' s' or what
    D.label(x+22, y+31, B.cut(title, 38), 18, C.fg, 4)
    D.label(x+22, y+70, B.cut(up.title ~= '' and up.title or up.label, 30), 21, C.fg, 4)
    if up.title ~= '' then D.label(x+22, y+96, (gap and 'Disponible:  ' or '')..up.label, 16, C.dim, 4, T.TEXT) end
    if left then
        D.rounded(x+22, y+118, a-44, 3, 1.5, C.rail, 120)
        D.rounded(x+22, y+118, math.max(3, (a-44)*left/8), 3, 1.5, C.accent)
    end
    local by = y+b-52
    W.button('card:cancel', x+22, by, card.done and 126 or 100, 36, card.done and not left and 'Volver a la serie' or 'Cancelar', function()
        if card.done then return S.quit() end
        if card.resume then mp.set_property_bool('pause', false) end
        S.card = nil
    end, {size=16, fill=C.soft})
    local px = x+22+(card.done and 134 or 108)
    W.button('card:next', px, by, x+a-22-px, 36, left and 'Reproducir ahora' or 'Reproducir', episode.go_next,
        {size=16, fill=C.solid, color=C.solid_fg, icon=G.play, width=left and 144 or 100})
end
function cards.stopped()
    local C, card = T.C, S.card
    D.rect(0, 0, D.w, D.h, '05040A', 90)
    local a, b = 470, 214
    local x, y = (D.w-a)/2, (D.h-b)/2
    W.box(x, y, a, b)
    D.glyph(x+26, y+46, G.unplug, 28, C.accent, 4)
    D.label(x+72, y+44, 'El vídeo se detuvo en '..B.clock(card.at), 23, C.fg, 4)
    D.label(x+28, y+90, B.cut(card.reason, 58), 17, C.dim, 4, T.TEXT)
    D.label(x+28, y+115, 'Tu progreso sigue guardado.', 17, C.dim, 4, T.TEXT)
    W.button('card:back', x+72, y+154, 164, 38, 'Volver a la serie', S.quit, {size=16, fill=C.soft, icon=G.back, width=142})
    W.button('card:retry', x+246, y+154, 200, 38, 'Reintentar desde '..B.clock(card.at), episode.retry, {size=16, fill=C.solid, color=C.solid_fg, icon=G.retry, width=180})
end
function cards.fluid()
    local C, card = T.C, S.card
    local a, b = 330, card.open and 156 or 130
    local x, y = D.w-a-28, 26
    W.box(x, y, a, b)
    D.glyph(x+22, y+31, G.info, 19, C.accent, 4)
    D.label(x+52, y+30, 'Fluido no está disponible', 18, C.fg, 4)
    D.label(x+22, y+62, 'El vídeo sigue en modo Original.', 16, C.dim, 4, T.TEXT)
    if card.open then D.label(x+22, y+86, B.cut(card.reason, 50), 15, C.dim, 4, T.TEXT) end
    W.button('card:why', x+12, y+b-48, 118, 34, card.open and 'Ocultar' or 'Ver motivo', function() card.open = not card.open end,
        {size=16, icon=card.open and G.down or G.right})
    W.button('card:ok', x+a-124, y+b-48, 102, 34, 'Entendido', function() S.card = nil end, {size=16, fill=C.soft})
end
return cards
