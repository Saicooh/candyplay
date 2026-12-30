import assert from 'node:assert/strict'
import { cpSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { tmpdir } from 'node:os'
import { spawnSync } from 'node:child_process'
import { locales } from './texts.mjs'
import { defaults } from '../src/lib/settings.ts'
import { tuning } from '../src/lib/tuning.ts'

const mpv = resolve('.tools/mpv/mpv.exe')
export const skip = !existsSync(mpv) || process.platform !== 'win32'
/** Run a Lua snippet against simulated mpv properties and return the contents of result.json. */
export function run(script, { lossless = true, opts = {}, choice, language = 'es' } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'candyplay-lua-'))
  try {
    cpSync(resolve('src-tauri/src/player/lua'), join(dir, 'candy'), { recursive: true })
    writeFileSync(join(dir, 'candy', 'main.lua'), fake + script + "\nmp.commandv('quit')")
    const all = { ...defaults, tuning, queue: [], episodes: [], ...opts }
    const texts = locales[language].player
    const guard = ['--demuxer=mkv', '--limite']
    const session = {
      title: '',
      label: '',
      path: 'D:/Serie - 01.mkv',
      mpv: 'mpv.exe',
      opts: all,
      choice,
      lossless,
      texts,
      guard,
    }
    writeFileSync(join(dir, 'session.json'), JSON.stringify(session))
    const args = ['--no-config', '--no-terminal', '--no-osc', '--vo=null', '--ao=null', '--idle=yes']
    const proc = spawnSync(
      mpv,
      [...args, '--force-window=no', '--load-scripts=no', '--log-file=run.log', '--script=candy'],
      { cwd: dir, windowsHide: true, timeout: 4500 },
    )
    const log = readFileSync(join(dir, 'run.log'), 'utf8').split('\n')
    const errors = log.filter((l) => /\[[ef]\]\[candy\]/.test(l)).join('\n')
    assert.equal(errors, '')
    assert.equal(proc.status, 0)
    const result = join(dir, 'result.json')
    return existsSync(result) ? JSON.parse(readFileSync(result, 'utf8')) : undefined
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
}
const fake = `
  local values = {['display-fps']=240, ['container-fps']=23.976, ['video-params/gamma']='bt.1886',
    ['display-sync-active']=true, ['lsfg-enable']=false, ['lsfg-version']='3.1', width=1920, height=1080,
    ['osd-dimensions']={w=1920, h=1080}}
  local sets, clock, tick = 0, 0, nil
  mp.get_time = function() return clock end
  local function get(name, default) if values[name] == nil then return default end return values[name] end
  mp.get_property, mp.get_property_number, mp.get_property_bool, mp.get_property_native = get, get, get, get
  local function set(name, value) values[name] = value; sets = sets+1 end
  mp.set_property, mp.set_property_number, mp.set_property_bool, mp.set_property_native = set, set, set, set
  local observed, timers = {}, {}
  mp.observe_property = function(name, _, fn) observed[name] = fn end
  mp.add_timeout = function(after, fn)
    local timer = {after=after, fn=fn, kill=function(t) t.dead = true end}
    timers[#timers+1] = timer
    return timer
  end
  local function expire(seconds)
    local due = timers
    timers = {}
    for _, t in ipairs(due) do
      if t.after > seconds then timers[#timers+1] = t elseif not t.dead then t.fn() end
    end
  end
  mp.add_periodic_timer = function(every, fn) if every == 0.25 then tick = fn end end
  -- Tests complete each subprocess by invoking its saved callback.
  local opened = {}
  mp.command_native_async = function(command, fn) opened[#opened+1] = {args=command.args, done=fn} end
  local messages = {}
  mp.register_script_message = function(name, fn) messages[name] = fn end
  local B = require 'base'
  local S = require 'state'
`
