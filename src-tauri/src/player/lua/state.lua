local B = require 'base'
local speech = require 'speech'
local cfg, session, now = B.cfg, B.session, B.now

local S = {
    ready=false, live=false, ended=false, position=0, duration=0,
    choice=session.choice or {}, remember=cfg.remember, changed=false, forget=false,
    info={tracks={}}, queue=cfg.queue or {}, marks=session.marks or {}, defects={},
    delay=session.delay or 0, scroll=0, last=now(),
    furthest=session.reached or 0, -- Furthest playback position used for spoiler filtering
    pause=false, mute=false, volume=80, speed=1, fullscreen=cfg.fullscreen or false, floating=false,
    fps=cfg.fps == true,
    hideDiscord=cfg.hideDiscord == true,
}
function S.wake() S.last = now(); S.dirty = true end
-- Count elapsed playing time independently of seeks, speed and resume position, and the video that went by.
local elapsed, played, last, playing = 0, 0, now(), false
function S.measure()
    local at = now()
    if playing then
        local step = math.max(0, math.min(3, at - last))
        elapsed, played = elapsed + step, played + step*S.speed
    end
    last = at
    playing = S.ready and S.live and not S.pause and not S.starved and not S.seeking and not S.ended
end
function S.save(final)
    S.measure()
    if not S.ready then return end
    local report = {night=S.night==true, deband=S.deband or 0, timer=S.timer, closeApp=S.closeApp, pos=S.position, dur=S.duration, ended=S.ended, open=S.open, queue=S.queue, choice=S.choice,
        live=S.live, paused=S.pause, elapsed=elapsed, played=played, draft=S.draft, buffering=S.starved == true, hideDiscord=S.hideDiscord,
        changed=S.changed, remember=S.remember, forget=S.forget, sub=S.external, info=S.info, fullscreen=S.fullscreen,
        delay=S.new_delay, marks=S.new_marks, defects=S.defects, volume=S.volume, speed=S.own_speed or S.speed, fps=S.fps}
    -- mpv may close the IPC client before the Lua shutdown handler runs.
    if final == true then B.write('status.json', report)
    else B.notify('status', report) end
end
function S.say(text, seconds)
    S.toast = {text=text, till=now()+(seconds or 1.6)}
    S.dirty = true
    speech.tell(text)
end
function S.quit() S.save(true); mp.commandv('quit') end
function S.moved(to)
    S.position = to
    S.furthest = math.max(S.furthest, to)
end

for name, kind in pairs({mute='bool', volume='number', speed='number'}) do
    mp.observe_property(name, kind, function(_, v)
        -- In a room, mpv plays a little faster or slower to stay with the others.
        if name == 'speed' and cfg.room then return end
        -- mpv's built-in speed shortcuts bypass the panel.
        if name == 'speed' and v and (v < B.min_speed or v > B.max_speed) then
            v = math.max(B.min_speed, math.min(B.max_speed, v))
            mp.set_property_number(name, v)
        end
        if v ~= nil then S[name] = v end
        if name == 'speed' and S.ready then S.save() end
        S.dirty = true
    end)
end
mp.observe_property('time-pos', 'number', function(_, v)
    if S.live and v then S.moved(v) end
end)
mp.observe_property('duration', 'number', function(_, v) if v and v > 0 then S.duration = v end end)
mp.observe_property('pause', 'bool', function(_, on)
    S.pause = on == true
    -- A room also pauses mpv to wait for the others, and tells the pauses itself.
    if S.pause and not cfg.room then S.wake() else S.dirty = true end
    S.save()
    if S.ready and not S.card and not cfg.room then
        speech.tell(on and B.t('time.paused', {time=speech.time(S.position, S.duration)}) or B.t('time.playing'))
    end
end)
mp.add_periodic_timer(1, S.save)
mp.register_event('shutdown', function() S.save(true) end)
return S
