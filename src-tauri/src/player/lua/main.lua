-- Candyplay · controles nativos sobre la salida de vídeo de mpv
local B = require 'base'
if B.session.probe then
    -- Solo se quieren las pistas y la duración
    mp.register_event('file-loaded', function()
        B.write('status.json', require('tracks').information())
        mp.commandv('quit')
    end)
    mp.register_event('end-file', function() mp.commandv('quit') end)
else
    require 'player'
end
