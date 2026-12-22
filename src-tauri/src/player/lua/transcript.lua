-- Segundo mpv: lee una pista de subtítulos entera mientras --stream-record la guarda.
local B = require 'base'
return function(file)
    local done = false
    local function finish(data)
        if done then return end
        done = true
        if data then B.write(file, data) end
        mp.commandv('quit')
    end
    mp.observe_property('demuxer-cache-state', 'native', function(_, v)
        if not v or not v['eof-cached'] then return end
        -- Lo guardado cuenta el tiempo desde la primera frase
        local range = (v['seekable-ranges'] or {})[1]
        finish({start=range and range.start or 0})
    end)
    mp.add_timeout(90, finish)
end
