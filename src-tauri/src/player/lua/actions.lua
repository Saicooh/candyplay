local B = require 'base'
local S = require 'state'
local T = require 'tracks'
local image = require 'image'
local speech = require 'speech'
local room = require 'room'
local cfg = B.cfg
local t = B.t
local A = {}

function A.pause() if not S.card and not room.blocked() then mp.commandv('cycle', 'pause') end end
local function tell_time() speech.later(function() return speech.time(S.position, S.duration) end) end
function A.seek(d)
    if room.blocked() then return end
    mp.commandv('seek', d, 'relative+exact')
    S.wake()
    tell_time()
end
function A.seek_to(v)
    if room.blocked() then return end
    mp.commandv('seek', math.max(0, math.min(v, S.duration)), 'absolute+exact')
    S.wake()
    tell_time()
end
function A.mute()
    mp.commandv('cycle', 'mute')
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
local function speed_label() return t('speed.set', {rate=B.rate(S.speed)}) end
function A.speed(value)
    if room.blocked() then return end
    local rate = math.max(B.min_speed, math.min(B.max_speed, math.floor(value*100+0.5)/100))
    if S.speed ~= rate and room.on then
        if not room.rate(rate) then return end
    elseif S.speed ~= rate then
        mp.set_property_number('speed', rate)
        S.speed = mp.get_property_number('speed', rate)
    end
    -- The open panel already displays the value. Only announce the final adjustment.
    if S.panel == 'speed' then speech.later(speed_label) else S.say(speed_label(), 1) end
    if not S.drag then S.save() end
end
local capturing = false
local function capture(target, clean)
    if capturing then return S.say(t('shot.saving')) end
    -- Avoid reinitializing the video renderer for SDR shots. Keep its tone mapping for HDR.
    local gamma = mp.get_property('video-params/gamma')
    mp.set_property_bool('screenshot-sw', gamma ~= nil and gamma ~= 'pq' and gamma ~= 'hlg')
    capturing = true
    local mode = clean and 'video' or 'subtitles'
    local pos = S.position
    local cmd = target and {'screenshot-to-file','capture.png',mode} or {'screenshot',mode}
    mp.command_native_async(cmd, function(ok)
        if ok and target then
            B.notify('capture',{target=target,at=pos})
        else
            capturing = false
            S.say(t(ok and 'shot.saved' or 'shot.failed'), 3)
        end
    end)
end
mp.register_script_message('candy-captured',function(result)
    capturing = false
    S.say(t(result=='copy' and 'tools.copied' or result=='scene' and 'tools.saved' or 'shot.failed'), 3)
end)
function A.capture() capture() end
function A.copy(clean) capture('copy',clean) end
function A.favorite() capture('scene',true) end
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

function A.pick(track)
    if track.type=='sub' and tostring(track.id)==mp.get_property('secondary-sid') then require('comfort').second() end
    S.choice[track.type] = {lang=T.language(track), region=T.region(track), title=track.title or '', id=track.id, signs=T.signs(track)}
    S.changed = true
    mp.set_property(T.PROP[track.type], tostring(track.id))
    S.rows = nil
    S.save()
    speech.tell(T.label(track))
end
function A.subs_off()
    require('comfort').second()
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
function A.delay(value, shared)
    S.delay = math.floor(value*10+0.5)/10
    S.new_delay = {value=S.delay, shared=shared or false}
    mp.set_property_number('sub-delay', S.delay)
    S.rows = nil
    S.save()
    speech.tell(t('subtitles.delay', {seconds=B.seconds(S.delay)}))
end
mp.observe_property('sub-delay', 'number', function(_, v)
    -- mpv's own key bindings can also change the subtitle delay.
    if S.ready and v and math.abs(v-S.delay) > 0.01 then A.delay(v) end
end)
local waiting
function A.add_subtitle()
    if waiting then return end
    waiting = true
    B.notify('subtitle', true)
end
mp.register_script_message('candy-subtitle-picked', function(path)
    if not waiting then return end
    waiting = nil
    if not path or path == '' then return end
    if mp.commandv('sub-add', path, 'select') then
        S.external = path
        S.info = T.information()
        local track = T.selected('sub')
        if track then A.pick(track) end
        S.say(t('subtitles.added'))
    else
        S.say(t('subtitles.unreadable'), 3)
    end
end)
return A
