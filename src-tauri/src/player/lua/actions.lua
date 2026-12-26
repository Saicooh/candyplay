-- Lo que se puede hacer durante el vídeo, venga de un botón o de una tecla.
local B = require 'base'
local S = require 'state'
local T = require 'tracks'
local image = require 'image'
local speech = require 'speech'
local cfg = B.cfg
local t = B.t
local A = {}

function A.pause() if not S.card then mp.commandv('cycle', 'pause') end end
local function tell_time() speech.later(function() return speech.time(S.position, S.duration) end) end
function A.seek(d) mp.commandv('seek', d, 'relative+exact'); S.wake(); tell_time() end
function A.seek_to(v) mp.commandv('seek', math.max(0, math.min(v, S.duration)), 'absolute+exact'); S.wake(); tell_time() end
function A.mute()
    mp.commandv('cycle', 'mute')
    -- Con el volumen a cero sigue sin oírse nada, igual que indica el icono.
    S.say(mp.get_property_bool('mute') and t('sound.muted') or S.volume == 0 and t('sound.volume', {n=0}) or t('sound.on'), 1)
end
function A.set_volume(value, unmute)
    local v = math.max(0, math.min(100, value))
    mp.set_property_number('volume', v)
    S.volume = mp.get_property_number('volume', v)
    if v > 0 and unmute ~= false and mp.get_property_bool('mute') then mp.set_property_bool('mute', false) end
end
function A.volume(d)
    A.set_volume(mp.get_property_number('volume', S.volume)+d, d > 0)
    S.say(t(mp.get_property_bool('mute') and 'sound.mutedVolume' or 'sound.volume', {n=math.floor(S.volume+0.5)}), 1)
    S.save()
end
function A.speed(value)
    mp.set_property_number('speed', value)
    S.speed = mp.get_property_number('speed', 1)
    S.say(t('speed.set', {rate=B.rate(S.speed)}), 1)
    S.save()
end
function A.capture()
    if mp.commandv('screenshot', 'subtitles') then
        S.say(t('shot.saved'))
    else
        S.say(t('shot.failed'), 3)
    end
end
function A.time()
    local text = speech.time(S.position, S.duration)
    if S.duration > 0 then text = t('time.left', {time=text, n=math.ceil(math.max(0, S.duration-S.position)/60)}) end
    S.say(text, 2.5)
end
function A.defect()
    S.defects[#S.defects+1] = {at=S.position, profile=image.profile()}
    S.save()
    S.say(t('defect.marked', {time=B.clock(S.position)}), 3)
end

-- Pistas

function A.pick(track)
    S.choice[track.type] = {lang=T.language(track), title=track.title or '', id=track.id, signs=T.signs(track)}
    S.changed = true
    mp.set_property(T.PROP[track.type], tostring(track.id))
    S.rows = nil
    S.save()
    speech.tell(T.label(track))
end
function A.subs_off()
    S.choice.sub = {off=true}
    S.changed = true
    mp.set_property('sid', 'no')
    S.rows = nil
    S.save()
    speech.tell(t('subtitles.off'))
end
function A.toggle_remember()
    S.remember = not S.remember
    S.changed, S.forget = true, not S.remember
    S.save()
end
-- Desfase de los subtítulos. Compartido, vale para todos los archivos del mismo grupo en la serie.
function A.delay(value, shared)
    S.delay = math.floor(value*10+0.5)/10
    S.new_delay = {value=S.delay, shared=shared or false}
    mp.set_property_number('sub-delay', S.delay)
    S.rows = nil
    S.save()
    speech.tell(t('subtitles.delay', {seconds=B.seconds(S.delay)}))
end
mp.observe_property('sub-delay', 'number', function(_, v)
    -- También lo cambian las teclas de mpv
    if S.ready and v and math.abs(v-S.delay) > 0.01 then A.delay(v) end
end)
local waiting
function A.add_subtitle()
    if waiting then return end
    os.remove('answer.json')
    B.write('request.json', {subtitle=true})
    waiting = mp.add_periodic_timer(0.2, function()
        local answer = B.read('answer.json')
        if not answer then return end
        waiting:kill()
        waiting = nil
        os.remove('answer.json')
        if not answer.path then return end
        if mp.commandv('sub-add', answer.path, 'select') then
            S.external = answer.path
            S.info = T.information()
            local track = T.selected('sub')
            if track then A.pick(track) end
            S.say(t('subtitles.added'))
        else
            S.say(t('subtitles.unreadable'), 3)
        end
    end)
end
return A
