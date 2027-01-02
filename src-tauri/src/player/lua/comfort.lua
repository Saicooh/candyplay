-- Optional playback tools. No extra buttons on the transport bar.
local B, S = require 'base', require 'state'
local t, cfg = B.t, B.cfg
local M = {}
-- mpv applies threshold / (16384 * pass) and samples out to range * pass.
-- Raise the first-pass cutoff for wider colour steps, keeping later samples local.
local presets = {
    {iterations=1, threshold=48,  range=16, grain=8},
    {iterations=2, threshold=112, range=12, grain=12},
    {iterations=3, threshold=192, range=10, grain=16},
}
function M.deband(level)
    local values = presets[level]
    if values then
        for key, value in pairs(values) do
            mp.set_property_number('deband-'..key, value)
        end
    end
    mp.set_property_bool('deband', values ~= nil)
    S.deband = values and level or 0
    S.dirty = true
end
function M.night(on)
    local filter = '@candy-night'
    if on then
        -- Short peaks are reduced, with a small makeup gain for quieter speech.
        if not mp.commandv('af','add',filter..':lavfi=[acompressor=threshold=0.1:ratio=5:attack=8:release=280:makeup=1.7]') then
            S.night = false
            return S.say(t('tools.audioError'), 3)
        end
    else mp.commandv('af','remove',filter) end
    S.night, S.dirty = on, true
end
local function position(secondary, delta)
    local value = secondary and (S.secondPos or 0) or S.subPos or 100
    if delta then
        value = math.min(100, math.max(0, value+delta*5))
        if secondary then S.secondPos = value else S.subPos = value end
        S.choice.subPos, S.choice.secondPos, S.changed = S.subPos, S.secondPos, true
        S.save()
        S.dirty = true
    end
    return value..'%'
end
function M.second(track)
    local key = track and tostring(track.id) or 'no'
    if key == mp.get_property('sid') and track then return end
    if not mp.set_property('secondary-sid', key) then return end
    local tracks = require 'tracks'
    S.choice.secondary = track and {lang=tracks.language(track), region=tracks.region(track), title=track.title or '', signs=tracks.signs(track)} or nil
    S.changed, S.dirty = true, true
    S.save()
end
function M.restore(tracks)
    local choice = S.choice
    S.subPos = type(choice.subPos)=='number' and math.max(0,math.min(100,choice.subPos)) or 100
    S.secondPos = type(choice.secondPos)=='number' and math.max(0,math.min(100,choice.secondPos)) or 0
    local second = choice.secondary
    if type(second)~='table' or mp.get_property('sid')=='no' then return end
    local best
    for _,track in ipairs(tracks.list('sub')) do
        if tostring(track.id)~=mp.get_property('sid') and tracks.language(track)==second.lang and
            tracks.region(track)==second.region and tracks.signs(track)==second.signs then
            if (track.title or '')==second.title then best=track; break end
            if second.lang~='' and second.lang~='und' then best=best or track end
        end
    end
    if best then mp.set_property('secondary-sid',tostring(best.id)) end
end
function M.secondary(panel, W, tracks)
    local rows = {}
    local current = mp.get_property('secondary-sid','no')
    rows[1] = W.row('panel:none',t('tools.none'),function() M.second() end,{on=current=='no'})
    for _, track in ipairs(tracks.list('sub')) do
        if tostring(track.id) ~= mp.get_property('sid') then
            rows[#rows+1] = W.row('panel:second'..track.id,tracks.label(track),
                function() M.second(track) end,{on=tostring(track.id)==current})
        end
    end
    if current ~= 'no' then
        rows[#rows+1] = W.gap
        for i, label in ipairs({t('tools.primary'), t('tools.secondPos')}) do
            rows[#rows+1] = W.stepper('panel:pos'..i, label, position(i==2),
                function(d) position(i==2,d) end)
        end
    end
    panel.list(380,rows)
end

local actions = {pause=true, close=true, suspend=true, shutdown=true}
local timer = not cfg.room and cfg.timer
if type(timer) == 'table' and actions[timer.action] and type(timer.deadline)=='number' then S.timer = timer end
M.minutes, M.action, M.at_end = 30, 'pause', true
function M.arm(at_end)
    S.timer = {action=M.action, deadline=not at_end and os.time()+60*M.minutes or nil}
    M.action = 'pause'
    S.save()
    S.say(M.label()..' · '..t(('tools.'..S.timer.action)), 3)
end
function M.label()
    if not S.timer then return end
    if not S.timer.deadline then return t('tools.endLabel') end
    return B.clock(S.timer.deadline-os.time())
end
function M.cancel()
    if S.card and S.card.kind=='power' then B.notify('countdown', '') end
    S.timer, S.card, S.focus = nil, nil, nil
    S.save()
    S.say(t('tools.cancelled'))
end
function M.fire()
    if not S.timer then return end
    local action = S.timer.action
    S.timer, S.card = nil, nil
    require('panels').close()
    mp.set_property_bool('pause',true)
    if action == 'close' then S.closeApp=true; S.quit()
    elseif action == 'pause' then S.say(t('tools.paused'),3)
    else
        if S.floating then require('window').float() end
        B.notify('countdown',action)
        S.card = {kind='power', action=action, until_time=B.now()+30}
        S.focus, S.toast = 'card:cancel', nil
        require('speech').tell(t(('tools.'..action))..'. '..t('tools.countdown',{n=30}))
    end
    S.save()
    return true
end
function M.tick()
    if S.timer and S.timer.deadline and S.ready then
        if os.time() >= S.timer.deadline and not S.open then M.fire()
        elseif S.panel then S.dirty = true end
    end
    local card = S.card
    if card and card.kind=='power' and B.now()>=card.until_time then
        S.card, S.focus = nil, nil
        B.notify('power',card.action)
    end
end
mp.add_periodic_timer(0.5, M.tick)
mp.register_script_message('candy-power-error',function() S.say(t('tools.powerError'),4) end)
return M
