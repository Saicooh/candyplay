-- Cuánto tarda este equipo con un modelo. Se usa al ajustar la imagen y deja el modelo preparado.
local B = require 'base'
local models = require 'models'
local mode = B.session.measure
if mode ~= 'off' then models.use(models.always(mode)) end
local samples, timer = {}, nil
mp.observe_property('time-pos', 'number', function(_, v)
    -- Las primeras imágenes todavía cargan el modelo
    if timer or not v or v < 0.5 then return end
    timer = mp.add_periodic_timer(0.1, function()
        local ms, running = models.cost('last')
        if mode ~= 'off' and not running then return mp.commandv('quit', 3) end
        samples[#samples+1] = ms
        if #samples < 15 then return end
        table.sort(samples)
        if mode ~= 'off' then models.mark(mode) end
        B.write('status.json', {ms=samples[8]})
        mp.commandv('quit')
    end)
end)
