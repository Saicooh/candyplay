-- Pantalla completa y ventana flotante.
local S = require 'state'
local M = {}
local W, H, MARGIN = 420, 236, 24
local before

function M.fullscreen()
    if S.floating then return M.float() end
    mp.commandv('cycle', 'fullscreen')
end
-- Vídeo pequeño por encima de las demás ventanas. Al salir recupera el tamaño que tenía.
function M.float()
    S.floating = not S.floating
    require('panels').close()
    S.focus = nil
    if S.floating then
        before = {fullscreen=S.fullscreen, maximized=mp.get_property_bool('window-maximized', false)}
        if S.fullscreen then mp.set_property_bool('fullscreen', false) end
        if before.maximized then mp.set_property_bool('window-maximized', false) end
        local function shrink()
            local w, h = mp.get_osd_size()
            before.w, before.h = w, h
            local k = mp.get_property_number('display-hidpi-scale', 1)
            local ratio = mp.get_property_number('video-params/aspect', W/H)
            mp.set_property_bool('border', false)
            mp.set_property_bool('ontop', true)
            mp.set_property('geometry', string.format('%dx%d-%d-%d', W*k, W*k/ratio, MARGIN*k, MARGIN*k))
        end
        -- Al dejar la pantalla completa hay que esperar a que se conozca el tamaño de la ventana
        if before.fullscreen or before.maximized then mp.add_timeout(0.25, function() if S.floating then shrink() end end)
        else shrink() end
    else
        mp.set_property_bool('ontop', false)
        mp.set_property_bool('border', true)
        if before.w then mp.set_property('geometry', string.format('%dx%d', before.w, before.h)) end
        if before.maximized then mp.set_property_bool('window-maximized', true) end
        if before.fullscreen then mp.set_property_bool('fullscreen', true) end
    end
    S.say(S.floating and 'Ventana flotante' or 'Tamaño anterior', 1.2)
    S.wake()
end
return M
