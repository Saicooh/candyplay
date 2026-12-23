-- Candyplay · controles nativos sobre la salida de vídeo de mpv
local B = require 'base'
local text = mp.get_opt('candy-text')
if text then
    require('transcript')(text)
elseif B.session.probe then
    -- Solo se quieren las pistas y la duración
    mp.register_event('file-loaded', function()
        B.write('status.json', require('tracks').information())
        mp.commandv('quit')
    end)
    mp.register_event('end-file', function() mp.commandv('quit') end)
elseif B.session.measure then
    require 'measure'
elseif not B.session.mute then
    require 'player'
end
