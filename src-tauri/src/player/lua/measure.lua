-- Cuánto tarda este equipo con un modelo. Se usa al ajustar la imagen y deja el modelo preparado.
local B = require 'base'
local models = require 'models'
local plan = B.session.measure ~= 'off' and models.plan(B.session.measure) or nil
if plan then models.use(models.always(plan)) end
local samples, timer = {}, nil
mp.observe_property('time-pos', 'number', function(_, v)
    -- Las primeras imágenes todavía cargan el modelo
    if timer or not v or v < 0.5 then return end
    timer = mp.add_periodic_timer(0.1, function()
        local ms, running = models.cost(plan, 'last')
        if plan and not running then return mp.commandv('quit', 3) end
        samples[#samples+1] = ms
        if #samples < 15 then return end
        table.sort(samples)
        if plan then models.mark(plan) end
        B.write('status.json', {ms=samples[8]})
        mp.commandv('quit')
    end)
end)
