-- Opciones del escalador elegido y de Lossless Scaling. Se ven enseguida, también en pausa.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local W = require 'widgets'
local A = require 'actions'
local scaler = require 'scaler'
local lossless = require 'lossless'
local speech = require 'speech'
local tune = require 'tune'
local t = B.t

local function row(engine, option, value, apply)
    local id = 'panel:tune-'..option.id
    local function name(of)
        if option.choices then return tune.name(engine, option.id, of) end
        return string.format('%g', of)..option.unit
    end
    local function set(to)
        tune.set(engine, option.id, to)
        speech.tell(type(to) == 'boolean' and t(to and 'states.on' or 'states.off', {name=option.name}) or option.name..', '..name(to))
        apply()
        S.dirty = true
    end
    if option.choices then
        local at = 1
        for i, choice in ipairs(option.choices) do if choice[1] == value then at = i end end
        return W.choice(id, option.name, name(value), function(d)
            set(option.choices[(at-1+d)%#option.choices+1][1])
        end)
    elseif type(value) == 'number' then
        return W.stepper(id, option.name, name(value), function(d)
            set(math.max(option.min, math.min(option.max, value+d*option.step)))
        end)
    end
    return W.row(id, option.name, function() set(not value) end, {h=50, on=value, switch=true, note=option.note})
end
local function draw(P, engine, apply)
    local rows, values = {}, tune.values(engine)
    for _, option in ipairs(tune.list(engine)) do rows[#rows+1] = row(engine, option, values[option.id], apply) end
    if tune.changed(engine) then
        rows[#rows+1] = W.divider
        rows[#rows+1] = W.row('panel:tune-reset', t('scale.saved'), function()
            tune.reset(engine)
            apply()
            S.dirty = true
        end, {icon=T.G.retry})
    end
    P.list(384, rows, function(x, y, a)
        W.checkbox('panel:remember', x+18, y, a-40, t('actions.remember'), S.remember, A.toggle_remember)
    end)
end
return {
    scaler=function(P)
        -- El escalador pudo cambiar con el panel abierto
        local engine = scaler.tuned()
        if #tune.list(engine) == 0 then return P.open('scale') end
        draw(P, engine, scaler.retune)
    end,
    lossless=function(P) draw(P, 'lsfg', lossless.retune) end,
}
