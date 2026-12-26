-- Los modos de ventana pertenecen a Candyplay. mpv ocupa siempre el área cliente.
local B = require 'base'
local S = require 'state'
local M = {}

local function request(action)
    B.write('window.json', {
        fullscreen=S.fullscreen, floating=S.floating, action=action,
        aspect=mp.get_property_number('video-params/aspect', 16/9),
    })
end
function M.minimize() request('minimize') end
function M.maximize() request('maximize') end
function M.drag() request('drag') end

function M.fullscreen()
    if S.floating then return M.float() end
    S.fullscreen = not S.fullscreen
    request()
    S.wake()
end
-- Mientras flota se conserva el modo al que se volverá, incluso si era pantalla completa.
function M.float()
    S.floating = not S.floating
    require('panels').close()
    S.focus = nil
    request()
    S.say(B.t(S.floating and 'actions.float' or 'window.unfloated'), 1.2)
    S.wake()
end
return M
