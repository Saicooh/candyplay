-- Estado de la reproducción. La aplicación lo lee de status.json mientras dura el vídeo.
local B = require 'base'
local speech = require 'speech'
local cfg, session, now = B.cfg, B.session, B.now

local S = {
    ready=false, live=false, ended=false, position=0, duration=0,
    choice=session.choice or {}, remember=cfg.remember, changed=false, forget=false,
    info={tracks={}}, queue=cfg.queue or {}, marks=session.marks or {}, defects={},
    delay=session.delay or 0, scroll=0, last=now(), hidden=false,
    furthest=session.reached or 0, -- Hasta dónde se ha visto alguna vez
    -- Propiedades de mpv que se consultan al dibujar
    pause=false, mute=false, volume=80, speed=1, fullscreen=cfg.fullscreen or false, floating=false,
    fps=cfg.fps == true, -- Contador de fotogramas en una esquina
    hideDiscord=cfg.hideDiscord == true,
}
function S.wake() S.last = now(); S.hidden = false; S.dirty = true end
function S.save()
    if not S.ready then return end
    B.write('status.json', {pos=S.position, dur=S.duration, ended=S.ended, open=S.open, queue=S.queue, choice=S.choice,
        live=S.live, paused=S.pause, buffering=S.starved == true, hideDiscord=S.hideDiscord,
        changed=S.changed, remember=S.remember, forget=S.forget, sub=S.external, info=S.info, fullscreen=S.fullscreen,
        delay=S.new_delay, marks=S.new_marks, defects=S.defects, volume=S.volume, speed=S.speed, fps=S.fps})
end
function S.say(text, seconds)
    S.toast = {text=text, till=now()+(seconds or 1.6)}
    S.dirty = true
    speech.tell(text)
end
function S.quit() S.save(); mp.commandv('quit') end
function S.moved(to)
    S.position = to
    S.furthest = math.max(S.furthest, to)
end

for name, kind in pairs({mute='bool', volume='number', speed='number'}) do
    mp.observe_property(name, kind, function(_, v)
        if v ~= nil then S[name] = v end
        S.dirty = true
    end)
end
mp.observe_property('time-pos', 'number', function(_, v)
    if S.live and v then S.moved(v) end
end)
mp.observe_property('duration', 'number', function(_, v) if v and v > 0 then S.duration = v end end)
mp.observe_property('pause', 'bool', function(_, on)
    S.pause = on == true
    S.dirty = true
    S.hidden = false
    S.save()
    if S.ready and not S.card then
        speech.tell(on and B.t('time.paused', {time=speech.time(S.position, S.duration)}) or B.t('time.playing'))
    end
end)
mp.add_periodic_timer(1, S.save)
mp.register_event('shutdown', S.save)
return S
