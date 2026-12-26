-- La ventana de vídeo no tiene controles que un lector de pantalla pueda recorrer. Lo que sí lee es su
-- nombre cuando cambia, así que el título lleva lo que se acaba de hacer o el control que tiene el foco.
local B = require 'base'
local M = {}
function M.tell(text)
    if B.session.announce and text and text ~= '' then B.write('title.json', text) end
end
local pending
-- Al mantener pulsada una tecla solo se dice el tiempo al que se llega
function M.later(text)
    if not B.session.announce then return end
    if pending then pending:kill() end
    pending = mp.add_timeout(0.5, function() M.tell(text()) end)
end
function M.time(position, duration)
    local text = B.clock(position)
    return duration > 0 and B.t('time.of', {position=text, duration=B.clock(duration)}) or text
end
return M
