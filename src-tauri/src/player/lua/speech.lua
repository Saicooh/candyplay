-- Screen readers can announce window title changes for controls drawn on the video.
local B = require 'base'
local M = {}
function M.tell(text)
    if B.session.announce and text and text ~= '' then B.write('title.json', text) end
end
local pending
-- Wait for key repeat to stop before announcing the seek position.
function M.later(text)
    if not B.session.announce then return end
    if pending then pending:kill() end
    pending = mp.add_timeout(0.5, function() M.tell(text()) end)
end
function M.time(position, duration)
    local text = B.clock(position)
    return duration > 0 and B.t('time.of', {position=text, duration=B.clock(duration)}) or text
end
return M
