-- Opciones de los escaladores y de Lossless Scaling. La lista llega de src/lib/tuning.ts.
local B = require 'base'
local S = require 'state'
local M = {}

function M.list(engine) return (B.cfg.tuning or {})[engine] or {} end
local function valid(option, value)
    if type(value) ~= type(option.value) then return false end
    if type(value) == 'number' then return value >= option.min and value <= option.max end
    if not option.choices then return true end
    for _, choice in ipairs(option.choices) do
        if choice[1] == value then return true end
    end
    return false
end
-- Lo elegido durante el vídeo, lo de Ajustes o lo recomendado
local function pick(engine, option)
    for _, from in ipairs({S.choice.tune or {}, B.cfg.tune or {}}) do
        local value = (from[engine] or {})[option.id]
        if valid(option, value) then return value end
    end
    return option.value
end
function M.values(engine)
    local values = {}
    for _, option in ipairs(M.list(engine)) do values[option.id] = pick(engine, option) end
    return values
end
function M.set(engine, id, value)
    S.choice.tune = S.choice.tune or {}
    S.choice.tune[engine] = S.choice.tune[engine] or {}
    S.choice.tune[engine][id] = value
    S.changed = true
    S.save()
end
function M.changed(engine) return (S.choice.tune or {})[engine] ~= nil end
function M.reset(engine)
    S.choice.tune[engine] = nil
    if not next(S.choice.tune) then S.choice.tune = nil end
    S.changed = true
    S.save()
end
-- El nombre que se muestra de un valor
function M.name(engine, id, value)
    for _, option in ipairs(M.list(engine)) do
        for _, choice in ipairs(option.id == id and option.choices or {}) do
            if choice[1] == value then return choice[2] end
        end
    end
    return tostring(value)
end
return M
