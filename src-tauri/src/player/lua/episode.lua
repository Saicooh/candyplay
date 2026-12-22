-- Qué se abre después, el final del vídeo y los cortes.
local B = require 'base'
local S = require 'state'
local cfg, session = B.cfg, B.session
local M = {}

-- La cola va antes que el siguiente episodio de la serie
function M.upcoming()
    local first = S.queue[1]
    if first then return {label=first.label, title=first.title, target={id=first.id, path=first.path}, queued=true} end
    if cfg.next then return {label=cfg.next.label, title=session.title, gap=cfg.next.gap, target={id=cfg.next.id}} end
end
function M.open(target)
    S.open = target
    S.quit()
end
function M.go_next()
    local up = M.upcoming()
    if up.queued then table.remove(S.queue, 1) end
    M.open(up.target)
end
function M.next()
    local up = M.upcoming()
    if not up then return S.say('Es el último episodio disponible') end
    if up.gap then
        S.card = {kind='next', gap=true, resume=not S.pause}
        S.dirty = true
        mp.set_property_bool('pause', true)
    else M.go_next() end
end
-- Al principio del episodio va al anterior. Más adelante vuelve a empezarlo.
function M.previous()
    if S.position > 5 then return mp.commandv('seek', 0, 'absolute+exact') end
    local before
    for _, e in ipairs(cfg.episodes or {}) do
        if e.now then break end
        if not e.missing then before = e end
    end
    if before then M.open({id=before.id}) else S.say('Es el primer episodio disponible') end
end

-- Cola ------------------------------------------------------------------------

function M.enqueue(item)
    S.queue[#S.queue+1] = item
    S.rows = nil
    S.save()
end
function M.move(i, step)
    local j = i+step
    if not S.queue[j] or not S.queue[i] then return end
    S.queue[i], S.queue[j] = S.queue[j], S.queue[i]
    S.rows = nil
    S.save()
end
function M.unqueue(i)
    table.remove(S.queue, i)
    S.rows = nil
    S.save()
end
-- mpv añade a su propia lista lo que se suelta sobre el vídeo. Aquí pasa a la cola de Candyplay.
mp.observe_property('playlist-count', 'number', function(_, count)
    if not count or count < 2 then return end
    local list = mp.get_property_native('playlist', {})
    local added = 0
    for i = 2, #list do
        local path = list[i].filename
        if path:match('%.%w+$') then
            M.enqueue({path=path, label=B.filename(path), title=''})
            added = added+1
        end
    end
    for i = #list, 2, -1 do mp.commandv('playlist-remove', i-1) end
    if added > 0 then S.say(added == 1 and '1 vídeo añadido a la cola' or added..' vídeos añadidos a la cola', 2.5) end
end)

-- Final y cortes ----------------------------------------------------------------

local function interrupted()
    S.live = false
    S.card = {kind='stopped', at=S.position, reason='El archivo terminó antes de lo previsto.'}
    S.dirty = true
    S.save()
    -- La comprobación puede tardar si la unidad de red no responde.
    mp.add_timeout(0.1, function()
        if S.card and S.card.kind == 'stopped' and not B.util.file_info(session.path) then
            S.card.reason = 'Se perdió la conexión con la carpeta '..session.folder..'.'
            S.dirty = true
        end
    end)
end
function M.retry()
    local at = S.card.at
    S.card = nil
    S.say('Reintentando…', 4)
    mp.set_property_bool('pause', false)
    mp.command_native({name='loadfile', url=session.path, flags='replace', options={start=string.format('%.3f', at)}})
end
local function finished()
    -- Un corte de red llega como un final normal. Solo cuenta si se alcanzó la duración conocida.
    local margin = math.min(math.max(5, S.duration*0.02), S.duration*0.1)
    if S.duration <= 0 or S.position < S.duration-margin then return interrupted() end
    S.ended = true
    S.save()
    local up = M.upcoming()
    if not up then return S.quit() end
    require('panels').close()
    S.card = {kind='next', gap=up.gap ~= nil, done=true}
    S.dirty = true
    -- Lo que se puso en la cola se quería ver a continuación
    if (cfg.autoNext or up.queued) and not up.gap then S.card.till = B.now()+8 end
end
mp.observe_property('eof-reached', 'bool', function(_, v)
    if v and S.ready and not S.card and not S.compare then finished() end
end)
mp.register_event('end-file', function(e)
    S.live = false
    if e.reason == 'error' then
        if not S.ready then return mp.commandv('quit', 2) end
        interrupted()
    end
end)
mp.register_event('playback-restart', function()
    S.live = true
    -- En pausa no llega otro aviso con la posición
    S.moved(mp.get_property_number('time-pos', S.position))
    S.dirty = true
    if S.ready then S.save() end
end)
return M
