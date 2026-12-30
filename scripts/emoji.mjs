// Turns src/assets/emoji into the shapes that the player draws, as layered ASS paths on a 32x32 grid.
// After adding one: node scripts/emoji.mjs, and give it a name in locales and a place in src/lib/reactions.ts.
import { readFileSync, writeFileSync } from 'node:fs'
import { reactions } from '../src/lib/reactions.ts'
const dir = new URL('../src/assets/emoji/', import.meta.url)
const N = (v) => String(Math.round(v * 16))
function path(d) {
  const tok = d.match(/[a-zA-Z]|-?(?:\d+\.\d*|\.\d+|\d+)(?:e-?\d+)?/g)
  let i = 0,
    x = 0,
    y = 0,
    cmd,
    out = [],
    mode = ''
  const num = () => +tok[i++]
  const put = (m, ...v) => {
    out.push((m !== mode ? m + ' ' : '') + v.map(N).join(' '))
    mode = m
  }
  while (i < tok.length) {
    if (/[a-zA-Z]/.test(tok[i])) cmd = tok[i++]
    if (cmd === 'M') {
      x = num()
      y = num()
      mode = ''
      put('m', x, y)
      cmd = 'L'
    } else if (cmd === 'L') {
      x = num()
      y = num()
      put('l', x, y)
    } else if (cmd === 'H') {
      x = num()
      put('l', x, y)
    } else if (cmd === 'V') {
      y = num()
      put('l', x, y)
    } else if (cmd === 'C') {
      const v = [num(), num(), num(), num(), num(), num()]
      x = v[4]
      y = v[5]
      put('b', ...v)
    } else if (cmd === 'Z') {
      /* ASS closes every shape */
    } else throw new Error(cmd)
  }
  return out.join(' ')
}
function ellipse(cx, cy, rx, ry, deg) {
  const k = 0.5523,
    a = (deg * Math.PI) / 180
  const p = (u, v) =>
    [cx + u * Math.cos(a) - v * Math.sin(a), cy + u * Math.sin(a) + v * Math.cos(a)].map(N).join(' ')
  return `m ${p(rx, 0)} b ${p(rx, ry * k)} ${p(rx * k, ry)} ${p(0, ry)} ${p(-rx * k, ry)} ${p(-rx, ry * k)} ${p(-rx, 0)} ${p(-rx, -ry * k)} ${p(-rx * k, -ry)} ${p(0, -ry)} ${p(rx * k, -ry)} ${p(rx, -ry * k)} ${p(rx, 0)}`
}
// Which piece each shape belongs to, to move them apart: hands and sparks, flames, mouths.
const PART = {
  clap: (i) => (i < 5 ? 1 : i < 12 ? 2 : 3),
  fire: (i) => i + 1,
  laugh: (i) => (i === 3 || i === 4 ? 2 : i > 4 ? 3 : 1),
  wow: (i) => (i === 5 ? 2 : 1),
  cry: (i) => (i === 5 ? 2 : 1),
}
const out = {}
for (const kind of reactions) {
  const svg = readFileSync(new URL(kind + '.svg', dir), 'utf8')
  const layers = []
  let i = 0
  for (const m of svg.matchAll(/<(path|ellipse) ([^>]*?)\/>/g)) {
    const at = Object.fromEntries([...m[2].matchAll(/([\w-]+)="([^"]*)"/g)].map((a) => [a[1], a[2]]))
    const color = at.fill === 'white' ? 'FFFFFF' : at.fill.slice(1).toUpperCase()
    const d =
      m[1] === 'path'
        ? path(at.d)
        : ellipse(+at.cx, +at.cy, +at.rx, +at.ry, +at.transform.match(/rotate\(([\d.]+)/)[1])
    const part = PART[kind]?.(i++) ?? 1
    const last = layers.at(-1)
    if (last && last.color === color && last.part === part) last.d += ' ' + d
    else layers.push({ color, part, d })
  }
  out[kind] = layers
}
const license = readFileSync(new URL('LICENSE', dir), 'utf8')
  .split('\n')
  .map((l) => l.replace(/^ {4}/, '').trimEnd())
  .join('\n')
  .trim()
let lua = `-- Fluent Emoji by Microsoft, in their flat style, converted to ASS paths on a 32x32 grid with 1/16-unit precision.
-- libass has no color fonts, so each emoji is a list of shapes from back to front.
--[[
${license}
]]
local SHAPES = {
`
for (const kind in out) {
  lua += `    ${kind}={\n`
  for (const l of out[kind]) lua += `        {color='${l.color}', part=${l.part}, path='${l.d}'},\n`
  lua += '    },\n'
}
lua += `}
local M = {ALL={${reactions.map((k) => `'${k}'`).join(', ')}}}
function M.has(kind) return SHAPES[kind] ~= nil end
local function bgr(hex) return hex:sub(5, 6)..hex:sub(3, 4)..hex:sub(1, 2) end
local function layer(put, path, color, x, y, left, top, wide, high, angle, alpha, blur)
    put(string.format('{\\\\an7\\\\pos(%.2f,%.2f)\\\\org(%.2f,%.2f)\\\\frz%.2f\\\\fscx%.2f\\\\fscy%.2f\\\\bord0\\\\shad0%s\\\\1c&H%s&\\\\1a&H%02X&\\\\p5}%s{\\\\p0}',
        left, top, x, y, angle, wide*100/32, high*100/32, blur or '', bgr(color), 255-math.floor(alpha*255+0.5), path))
end
-- \`put\` receives each shape. \`o\` can stretch, turn and fade it, move its pieces and give it a shadow.
function M.draw(put, kind, x, y, size, o)
    o = o or {}
    local wide, high, angle, alpha = size*(o.sx or 1), size*(o.sy or 1), o.angle or 0, o.alpha or 1
    -- A flame stretches from its base, and the rest from the middle.
    local pivot = o.pivot or 0.5
    local left, top, unit = x-wide/2, y+size*(pivot-0.5)-high*pivot, size/32
    if o.shadow then
        local first = SHAPES[kind][1]
        layer(put, first.path, '000000', x, y, left, top+size*0.05, wide, high, angle, alpha*0.45, string.format('\\\\blur%.1f', size*0.06))
    end
    for _, s in ipairs(SHAPES[kind]) do
        local p = o.parts and o.parts[s.part]
        if not p then layer(put, s.path, s.color, x, y, left, top, wide, high, angle, alpha)
        elseif (p.alpha or 1) > 0 then
            -- Each piece grows from its own point, in units of the grid.
            local k, cx, cy = p.k or 1, p.x or 16, p.y or 16
            layer(put, s.path, s.color, x, y, left+(cx*(1-k))*wide/32+(p.dx or 0)*unit, top+(cy*(1-k))*high/32+(p.dy or 0)*unit,
                wide*k, high*k, angle, alpha*(p.alpha or 1))
        end
    end
end
-- Only the outline, for the small ones that come off.
function M.plain(put, kind, x, y, size, color, angle, alpha)
    layer(put, SHAPES[kind][1].path, color, x, y, x-size/2, y-size/2, size, size, angle, alpha)
end
return M
`
writeFileSync(new URL('../src-tauri/src/player/lua/emoji.lua', import.meta.url), lua)
