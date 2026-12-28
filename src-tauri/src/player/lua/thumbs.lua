-- Miniaturas de la línea de tiempo. Un segundo mpv saca un fotograma cuando se señala un punto, así que
-- la búsqueda no espera por ellas: si el archivo tarda, simplemente no aparecen.
local B = require 'base'
local S = require 'state'
local D = require 'draw'
local M = {}
local WIDTH = 168
local mode = B.cfg.thumbs or 'local'
local enabled = B.session.mpv ~= nil and (mode == 'always' or (mode == 'local' and not B.session.remote))
local ready, failed, count = {}, 0, 0
local running, pending, shown

local function cancel()
    if pending then pending.timer:kill(); pending = nil end
end

local function size()
    local ratio = mp.get_property_number('video-params/aspect', 16/9)
    local w = math.floor(WIDTH*D.scale/2)*2
    return w, math.floor(w/ratio/2)*2, ratio
end
local function make(job)
    running = job
    local file = 'mini-'..count..'.bgra'
    count = count+1
    mp.command_native_async({name='subprocess', playback_only=false, capture_stdout=false, capture_stderr=false, args={
        B.session.mpv, '--no-config', '--load-scripts=no', '--no-terminal', '--no-idle', '--keep-open=no', '--force-window=no',
        '--audio=no', '--sub=no', '--hr-seek=no', '--hwdec=no',
        '--vd-lavc-threads=2', '--vd-lavc-skiploopfilter=all', '--demuxer-readahead-secs=0', '--demuxer-max-bytes=8MiB', '--sws-scaler=fast-bilinear',
        '--start='..job.at, '--frames=1', '--vf=lavfi=[scale='..job.w..':'..job.h..':flags=fast_bilinear,format=bgra]',
        '--ovc=rawvideo', '--of=rawvideo', '--o='..file, '--', B.session.path}},
        function()
            running = nil
            local info = B.util.file_info(file)
            if info and info.size == job.w*job.h*4 then
                ready[job.key] = file
                failed = 0
            else
                ready[job.key] = false
                failed = failed+1
                -- Un formato que no se puede leer así no va a mejorar
                if failed >= 4 then enabled = false end
            end
            S.dirty = true
        end)
end
-- Alto que ocupa la miniatura, o nada si no está lista
function M.show(at, center, bottom)
    if not enabled or S.duration <= 0 then return end
    local w, h, ratio = size()
    if w < 32 or h < 18 then return end
    local step = math.max(2, S.duration/240)
    local slot = math.floor(at/step)
    local key = slot..'@'..w
    -- No iniciar otro mpv por cada tramo que el puntero cruza sin detenerse.
    if pending and pending.key ~= key then cancel() end
    local file = ready[key]
    if file == nil and not running and not pending then
        local job = {key=key, at=string.format('%.2f', slot*step), w=w, h=h}
        pending = {key=key, timer=mp.add_timeout(0.05, function()
            pending = nil
            make(job)
        end)}
    end
    if not file then return M.hide(true) end
    local x = math.floor(math.max(8*D.scale, math.min(center*D.scale-w/2, D.w*D.scale-w-8*D.scale)))
    local y = math.floor(bottom*D.scale-h)
    local place = key..x..','..y
    if shown ~= place then
        shown = place
        mp.commandv('overlay-add', 1, x, y, file, 0, 'bgra', w, h, w*4)
    end
    return WIDTH/ratio, x/D.scale, WIDTH
end
function M.hide(keep)
    if not keep then cancel() end
    if shown then
        shown = nil
        mp.commandv('overlay-remove', 1)
    end
end
return M
