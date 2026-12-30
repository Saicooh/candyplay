-- The reactions that fly over the video. They have their own layer and their own clock, so that moving them
-- doesn't draw the controls again. Each one is worked out from its age, with nothing to keep between frames.
local B = require 'base'
local S = require 'state'
local T = require 'theme'
local D = require 'draw'
local E = require 'emoji'
local people = require 'people'
local cfg, now = B.cfg, B.now
local M = {right=0, base=0, rise=0, size=52}
local LIFE, STILL, MOST = 2.9, 2.2, 28
local COMBO, TOGETHER = 1.6, 2 -- Seconds between two that belong together
local list, combos, lately, burst_at = {}, {}, {}, {}
local overlay, timer
local frame
local sin, cos, floor, max, min, random, PI = math.sin, math.cos, math.floor, math.max, math.min, math.random, math.pi

function M.moving() return #list > 0 end
function M.clear()
    list, combos, lately, burst_at = {}, {}, {}, {}
    if timer then timer:kill(); timer = nil end
    if overlay then overlay.data = ''; overlay:remove() end
end
-- Where they come out, how high they can get and how big they are. The ones in the air keep their way.
function M.place(right, base, top)
    M.right, M.base = right, base
    M.size = max(34, min(54, D.h*0.078))
    M.rise = max(40, min(380, (base-top)*0.86))
end

local data = {}
local function put(text) data[#data+1] = text end
-- Something different for each piece, and always the same for the same piece.
local function noise(r, i, k)
    local n = sin(i*12.9898+r.phase*78.233+(k or 0)*37.719)*43758.5453
    return n-floor(n)
end
local function where(r, age)
    local p = age/LIFE
    return r.x+r.drift*p+(sin(age*r.sway+r.phase)-sin(r.phase))*(5+9*p), r.base-r.rise*(1-(1-p)^2.1)
end
-- `draw` receives each piece, with its share of life, and where the reaction was when it came off.
local function trail(r, age, every, life, draw)
    if r.plain then return end
    for i = max(1, math.ceil((age-life)/every)), floor(age/every) do
        local born = i*every
        if born < LIFE-0.7 then draw(i, (age-born)/life, where(r, born)) end
    end
end
local function dot(x, y, size, color, alpha)
    D.shape_to(put, x-size/2, y-size/2, string.format('m %.1f 0 b %.1f 0 %.1f %.1f %.1f %.1f b %.1f %.1f %.1f %.1f %.1f %.1f b %.1f %.1f 0 %.1f 0 %.1f b 0 %.1f %.1f 0 %.1f 0',
        size/2, size*0.78, size, size*0.22, size, size/2, size, size*0.78, size*0.78, size, size/2, size,
        size*0.22, size, size*0.78, size/2, size*0.22, size*0.22, size/2), color, 255-floor(255*alpha))
end
local function drop(x, y, size, color, alpha)
    D.shape_to(put, x-size/2, y-size*0.7, string.format('m %.1f 0 b %.1f %.1f %.1f %.1f %.1f %.1f b %.1f %.1f 0 %.1f 0 %.1f b 0 %.1f %.1f %.1f %.1f 0',
        size/2, size*0.62, size*0.4, size, size*0.6, size, size*0.9, size, size*1.42, size*1.42, size*0.9, size*0.6, size*0.38, size*0.4, size/2),
        color, 255-floor(255*alpha))
end
local function star(x, y, size, color, alpha)
    local a, b = size/2, size*0.11
    D.shape_to(put, x-a, y-a, string.format('m %.1f 0 l %.1f %.1f %.1f %.1f %.1f %.1f %.1f %.1f %.1f %.1f 0 %.1f %.1f %.1f',
        a, a+b, a-b, size, a, a+b, a+b, a, size, a-b, a+b, a, a-b, a-b), color, 255-floor(255*alpha))
end

-- What each one does while it goes up: how it stretches, turns and moves, and what comes off it.
local ACT = {}
function ACT.heart(r, age, fade)
    trail(r, age, 0.24, 1, function(i, q, x, y)
        local size = r.size*(0.2+0.16*noise(r, i))*(1-q*0.4)
        E.plain(put, 'heart', x+(noise(r, i, 1)-0.5)*r.size*1.1, y+r.size*0.3+q*16, size, i%2 == 0 and 'FF7A9C' or 'F8312F',
            (noise(r, i, 2)-0.5)*50, (1-q)*0.9*fade)
    end)
    local beat = max(0, sin(age*11))^4+0.6*max(0, sin(age*11-1.1))^4
    return {sx=1+0.2*beat, sy=1+0.16*beat}
end
function ACT.laugh(r, age, fade)
    trail(r, age, 0.19, 0.6, function(i, q, x, y)
        local side = i%2 == 0 and 1 or -1
        drop(x+side*r.size*(0.42+0.55*q), y-r.size*(0.1+0.5*sin(PI*q*0.8))+r.size*0.9*q*q, r.size*0.15, '5AB0FF', (1-q*q)*fade)
    end)
    return {angle=15*sin(age*19), sy=1+0.07*sin(age*38), dy=-math.abs(sin(age*9.5))*r.size*0.16,
        parts={[2]={k=1+0.14*max(0, sin(age*19)), y=16}}}
end
function ACT.wow(r, age, fade)
    trail(r, age, 0.3, 0.75, function(i, q, x, y)
        local a = noise(r, i)*2*PI
        star(x+cos(a)*r.size*(0.62+0.3*q), y+sin(a)*r.size*(0.62+0.3*q), r.size*0.4*sin(PI*q), 'FFE28A', fade)
    end)
    local swell = min(1, age/0.7)
    local fright = age < 0.75 and sin(age*70)*(0.75-age)*5 or 0
    return {sx=1+0.2*swell, sy=1+0.2*swell, dx=fright, angle=fright*1.5, parts={[2]={k=0.6+0.55*swell+0.08*sin(age*9), y=23}}}
end
function ACT.cry(r, age, fade)
    trail(r, age, 0.13, 0.7, function(i, q, x, y)
        local side = i%2 == 0 and 1 or -1
        drop(x+side*r.size*(0.26+0.3*q), y+r.size*(0.32+1.3*q*q), r.size*(0.13+0.07*noise(r, i)), '5AB0FF', (1-q^3)*fade)
    end)
    return {angle=7*sin(age*7), dx=sin(age*46)*1.1, sy=1+0.04*sin(age*23), parts={[2]={k=1+0.16*sin(age*13), y=16}}}
end
function ACT.fire(r, age, fade)
    trail(r, age, 0.1, 0.8, function(i, q, x, y)
        dot(x+(noise(r, i)-0.5)*r.size*0.8+sin(q*7+i)*4, y-r.size*(0.1+0.85*q), r.size*(0.08+0.08*noise(r, i, 1))*(1-q*0.6),
            i%3 == 0 and 'FF6723' or 'FFC83D', (1-q)*fade)
    end)
    return {pivot=0.94, sx=1+0.07*sin(age*21), sy=1+0.13*sin(age*16+1)+0.05*sin(age*37), angle=4*sin(age*8),
        parts={[2]={k=0.94+0.13*sin(age*27), x=15.5, y=29}}}
end
function ACT.clap(r, age, fade)
    local BEAT = 0.29
    trail(r, age, BEAT, 0.34, function(i, q, x, y)
        for j = 1, 6 do
            local a = -PI/2+(j-3.5)*0.52
            local far = r.size*(0.5+0.42*(1-(1-q)^2))
            star(x+cos(a)*far, y+sin(a)*far, r.size*0.24*(1-q), 'FFE28A', fade)
        end
    end)
    local apart = math.abs(sin(PI*age/BEAT))
    local hit = age > BEAT*0.6 and max(0, 1-apart*2.2) or 0
    return {sx=1+0.08*hit, sy=1-0.06*hit, angle=-4+4*hit,
        parts={{dx=-2.8*apart, dy=0.4*apart}, {dx=1.8*apart, dy=-0.4*apart}, {k=0.7+0.5*hit, x=5, y=6, alpha=hit}}}
end

-- The rest have one piece, so they move as a whole.
ACT.hearteyes, ACT.love, ACT.tear, ACT.plead, ACT.broken = ACT.heart, ACT.heart, ACT.cry, ACT.cry, ACT.cry
ACT.scream, ACT.mindblown, ACT.eyes = ACT.wow, ACT.wow, ACT.wow
function ACT.rofl(r, age, fade)
    local o = ACT.laugh(r, age, fade)
    o.angle = 38*sin(age*7)
    return o
end
function ACT.angry(r, age, fade)
    trail(r, age, 0.14, 0.6, function(i, q, x, y)
        local side = i%2 == 0 and 1 or -1
        dot(x+side*r.size*(0.4+0.5*q), y-r.size*(0.25+0.4*q), r.size*(0.1+0.14*q), 'E8E6EE', (1-q)*0.8*fade)
    end)
    return {dx=sin(age*52)*1.8, angle=3*sin(age*41), sx=1+0.06*sin(age*12), sy=1+0.06*sin(age*12)}
end
function ACT.sleepy(r, age, fade)
    trail(r, age, 0.5, 1.3, function(i, q, x, y)
        D.label_to(put, x+r.size*(0.35+0.4*q)+sin(q*6+i)*3, y-r.size*(0.3+0.8*q), 'Z', floor(r.size*(0.24+0.2*q)), 'BFD8FF', sin(PI*q)*fade)
    end)
    return {angle=8*sin(age*2.2), sy=1+0.05*sin(age*3.4), pivot=0.9}
end
local PAPER = {'FF7A9C', '5AB0FF', 'FFC83D', '6FD08C', 'B58CFF'}
function ACT.party(r, age, fade)
    trail(r, age, 0.07, 0.95, function(i, q, x, y)
        local a = noise(r, i)*2*PI
        local far = r.size*(0.4+0.8*(1-(1-q)^2))
        dot(x+cos(a)*far, y+sin(a)*far+r.size*0.9*q*q, r.size*(0.08+0.06*noise(r, i, 1)), PAPER[i%5+1], (1-q*q)*fade)
    end)
    return {angle=9*sin(age*11), sy=1+0.08*sin(age*22)}
end
ACT.partying, ACT.hundred = ACT.party, ACT.party
function ACT.popcorn(r, age, fade)
    trail(r, age, 0.12, 0.8, function(i, q, x, y)
        local side = noise(r, i)-0.5
        dot(x+side*r.size*(0.6+1.3*q), y-r.size*(0.4+0.8*sin(PI*q*0.8))+r.size*q*q, r.size*(0.13+0.06*noise(r, i, 1)), i%3 == 0 and 'FFE9A8' or 'FFF8E4', (1-q^3)*fade)
    end)
    return {angle=5*sin(age*17), sy=1+0.07*math.abs(sin(age*13)), pivot=0.95}
end
-- A couple of nods, for the ones that only say something.
local function nod(_, age)
    local hop = math.abs(sin(age*5.5))
    return {dy=-hop*7, angle=8*sin(age*5.5), sx=1+0.05*(1-hop), sy=1-0.07*(1-hop)+0.05*hop}
end

-- Several people feel the same at once.
local function burst(r, age)
    local q = age/0.95
    if not r.burst or q >= 1 then return end
    local x, y = r.x, r.base
    for i = 1, 11 do
        local a = (i+noise(r, i))/11*2*PI
        local far = r.size*(0.5+(1.5+0.9*noise(r, i, 1))*(1-(1-q)^3))
        E.draw(put, r.kind, x+cos(a)*far, y+sin(a)*far*0.85+70*q*q, r.size*0.38*(1-q*0.5),
            {angle=(noise(r, i, 2)-0.5)*400*q, alpha=min(1, (1-q)*2.2)})
    end
end
local names = {}
local function tag(r, x, y, scale, fade, at)
    local c = r.combo
    if c.leader ~= r then return end
    if c.name then
        local wide = names[c.name]
        if not wide then
            wide = D.text_width(c.name, 13*4)/4
            names[c.name] = wide
        end
        local a, top = wide+18, y+r.size*0.62
        D.rounded_to(put, x-a/2, top, a, 21, 10.5, '121218', 255-floor(190*fade))
        D.label_to(put, x, top+9.5, c.name, 13, people.tone(c.color, '121218'), fade)
    end
    if c.n > 1 then
        -- The count jumps each time it goes up.
        local jump = cfg.reducedMotion and 0 or max(0, 1-(at-c.at)/0.22)
        put(string.format('{\\an5\\pos(%.1f,%.1f)\\fn%s\\fs%.1f\\b1\\frz%d\\shad0\\bord2.4\\3c&H18121A&\\1c&H%s&\\alpha&H%02X&\\q2}×%d',
            x+r.size*0.66*scale, y-r.size*0.42*scale, T.BOLD, (20+min(10, c.n*0.7))*(1+0.35*jump), 8, '3DC8FF', 255-floor(255*fade), c.n))
    end
end
local function draw(r, at)
    local age = at-r.start
    if cfg.reducedMotion then
        local fade = max(0, min(1, (age+0.02)/0.15, (STILL-age)/0.4))
        E.draw(put, r.kind, r.x, r.base, r.size, {alpha=fade, shadow=true})
        return tag(r, r.x, r.base, 1, fade, at)
    end
    local fade = min(1, (LIFE-age)/0.55)
    burst(r, age)
    local x, y = where(r, age)
    local o = (ACT[r.kind] or nod)(r, age, fade)
    -- It pops out past its size and settles.
    local pop = max(0, 1-math.exp(-7.5*age)*cos(15*age))
    if age > LIFE-0.45 then pop = pop*(1+0.25*(age-LIFE+0.45)/0.45) end
    o.sx, o.sy = (o.sx or 1)*pop, (o.sy or 1)*pop
    o.angle = (o.angle or 0)+r.tilt*(1-0.6*age/LIFE)
    o.alpha, o.shadow = fade, true
    x, y = x+(o.dx or 0), y+(o.dy or 0)
    E.draw(put, r.kind, x, y, r.size, o)
    tag(r, x, y, pop, fade, at)
end

local last_x = 0
local function launch(r, at)
    r.live, r.start = true, at
    local c = combos[r.key]
    if not c or at-c.at > COMBO then c = {n=0, name=r.name, color=r.color}; combos[r.key] = c end
    c.n, c.at, r.combo = c.n+1, at, c
    -- The name goes with one of them. When that one is already high, it changes to a new one.
    if not c.leader or at-c.leader.start > (cfg.reducedMotion and 0 or 1.1) then c.leader = r end
    r.size = M.size*(0.94+0.14*random())*(1+min(0.45, (c.n-1)*0.035))
    r.base = M.base
    if cfg.reducedMotion then
        local used, slot = {}, 0
        for _, other in ipairs(list) do if other.live and other ~= r then used[other.slot] = true end end
        while used[slot] do slot = slot+1 end
        r.size, r.slot = M.size, slot
        r.x, r.base = M.right-44-(slot%3)*98, M.base-floor(slot/3)*86
        return
    end
    -- Anywhere in a band beside the edge, but never on top of the one before.
    local band = max(20, min(210, M.right*0.36))
    local x = random()*band
    if math.abs(x-last_x) < band/3.5 then x = (x+band*(0.35+0.3*random()))%band end
    last_x = x
    r.x, r.rise = M.right-30-x, M.rise*(0.78+0.22*random())
    r.drift, r.tilt = (random()-0.5)*90, (random()-0.5)*26
    r.sway, r.phase = 2.2+1.4*random(), random()*6.28
    -- With many at once, what comes off them would hide the video.
    r.plain = #list > 14 or c.n > 6 and c.n%2 == 0
    local others = lately[r.kind] or {}
    lately[r.kind] = others
    others[r.who] = at
    for who, when in pairs(others) do
        if who ~= r.who and at-when < TOGETHER and at-(burst_at[r.kind] or -10) > 1.2 then
            r.burst, r.size, burst_at[r.kind] = true, r.size*1.35, at
            break
        end
    end
end

local function step()
    timer = nil
    if not S.ready then return end
    local at, life = now(), cfg.reducedMotion and STILL or LIFE
    for i = #list, 1, -1 do if list[i].live and at-list[i].start >= life then table.remove(list, i) end end
    data = {}
    for i = 1, #list do
        local r = list[i]
        if not r.live and at >= r.start then launch(r, at) end
        if r.live then draw(r, at) end
    end
    if not overlay then
        overlay = mp.create_osd_overlay('ass-events')
        overlay.z = 1
    end
    if #list == 0 then
        overlay.data = ''
        overlay:remove()
        S.dirty = true
        return
    end
    overlay.res_x, overlay.res_y, overlay.data = D.w, D.h, table.concat(data, '\n')
    overlay:update()
    timer = mp.add_timeout(cfg.reducedMotion and 1/20 or frame, step)
end
-- `person` has a name only if it has to be shown: nobody needs to read their own.
function M.add(kind, person, times)
    if not S.ready or M.right == 0 then return end
    local at = now()
    -- What someone sent all at once comes out one after another, as it was pressed.
    local gap = times > 1 and min(0.1, 1.1/times) or 0
    for i = 1, times do
        list[#list+1] = {kind=kind, who=person.id, key=person.id..kind, name=person.name, color=person.color, start=at+(i-1)*gap}
    end
    while #list > MOST do table.remove(list, 1) end
    S.dirty = true
    if timer then return end
    local hz = mp.get_property_number('display-fps', 0)
    if hz <= 0 then hz = 60 end
    while hz > 125 do hz = hz/2 end
    frame = 1/hz
    step()
end
return M
