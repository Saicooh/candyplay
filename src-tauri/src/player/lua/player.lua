-- Reproductor con sus controles.
local B = require 'base'
local S = require 'state'
local tracks = require 'tracks'
local image = require 'image'
local scaler = require 'scaler'
local speech = require 'speech'
require 'screen'
require 'input'
local cfg, session = B.cfg, B.session
local t = B.t

mp.register_event('file-loaded', function()
    local first = not S.ready
    S.ready = true
    S.card = nil
    S.duration = mp.get_property_number('duration', S.duration)
    tracks.select('audio', S.choice.audio, cfg.audio)
    local found = tracks.select('sub', S.choice.sub, cfg.subs)
    if S.delay ~= 0 then mp.set_property_number('sub-delay', S.delay) end
    S.info = tracks.information()
    S.wake()
    S.save()
    if image.wanted then image.verify() end
    scaler.verify()
    if not first then return end
    speech.tell(t('start.playing', {title=session.title, label=session.label}))
    if #tracks.list('sub') > 0 and not found then
        S.say(t('start.noSubtitles', {language=tracks.IN_SENTENCE[cfg.subs] or t('start.yourLanguage'), key=B.keyname(cfg.keys.tracks)}), 4)
    elseif not S.choice.sub and #tracks.ambiguous() > 0 then
        S.panel = 'doubt'
    end
end)
