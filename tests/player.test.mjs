import { test } from 'node:test'
import assert from 'node:assert/strict'
import { existsSync, mkdtempSync, writeFileSync, readFileSync, rmSync, cpSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { tmpdir } from 'node:os'
import { spawnSync } from 'node:child_process'
import { defaults, skins } from '../src/lib/settings.ts'
const mpv = resolve('.tools/mpv/mpv.exe')
test(
  'Controles, pistas y menús de cada skin en ventanas grandes y pequeñas',
  { skip: !existsSync(mpv) || process.platform !== 'win32' },
  () => {
    const dir = mkdtempSync(join(tmpdir(), 'candyplay-check-'))
    try {
      cpSync(resolve('src-tauri/src/player/lua'), join(dir, 'candy'), { recursive: true })
      // mpv sin salida de vídeo ni sonido. Se comprueban las órdenes de dibujo y las zonas de interacción.
      writeFileSync(
        join(dir, 'candy', 'main.lua'),
        `
    local w,h=1280,720
    mp.get_osd_size=function() return w,h end
    mp.set_mouse_area=function() end
    local overlay={update=function()end, remove=function()end}
    mp.create_osd_overlay=function() return overlay end
    local B=require 'base'
    local S=require 'state'
    local W=require 'widgets'
    local D=require 'draw'
    local screen=require 'screen'
    local panels=require 'panels'
    S.ready=true
    S.duration,S.position=1420,494
    for _,width in ipairs({620,640,680,810,900,1024,1280,1920}) do
      w,h=width,math.floor(width*9/16)
      for _,size in ipairs({85,100,115}) do
        B.cfg.size=size
        S.last=B.now()-B.cfg.hide+0.12
        screen.draw()
        assert(overlay.data:find('08:14',1,true))
        local ids={}
        local right=0
        for _,b in ipairs(W.hits) do
          ids[b.id]=true
          assert(b.x>=0 and b.x+b.w<=D.w+1, b.id..' fuera de la ventana')
          if b.id~='bar:time' and b.id~='bar:quit' and not b.id:find('^window:') then
            assert(b.x>=right-1, b.id..' solapado en '..width..'/'..size..' x='..b.x..' borde='..right)
            right=b.x+b.w
          end
        end
        assert(ids['bar:pause'] and ids['bar:tracks'] and ids['bar:time'])
        assert(ids['bar:more'] and ids['bar:full'], 'Falta un acceso en la barra')
        assert(ids['bar:quit'] and ids['window:minimize'] and ids['window:maximize'] and ids['window:close'])
        for _,panel in ipairs({'tracks','more','list','speed'}) do
          panels.open(panel)
          screen.draw()
          assert(#W.hits>0)
          for _,b in ipairs(W.hits) do
            if b.w>0 then
              assert(b.x>=0 and b.x+b.w<=D.w+1 and b.y>=0 and b.y+b.h<=D.h+1, b.id..' fuera del vídeo')
            end
          end
          panels.close()
        end
      end
    end
    -- Probar los manejadores reales sin generar pulsaciones en el escritorio.
    local keys={}
    mp.add_forced_key_binding=function(key, _, fn) keys[key]=fn end
    local click
    mp.set_key_bindings=function(bindings, name)
      if name=='candy-panel' then click=bindings[1][3] end
    end
    mp.enable_key_bindings=function() end
    require 'input'
    w,h=680,460
    S.last=-math.huge
    screen.draw()
    assert(not screen.visible)
    keys.mouse_move()
    screen.draw()
    assert(screen.visible, 'Mover el puntero debe revelar los controles')
    B.cfg.keys.full='v'
    S.focus='bar:full'
    screen.draw()
    assert(overlay.data:find('Pantalla completa   ·   V',1,true))
    S.focus='bar:more'
    keys.ENTER()
    assert(S.panel=='more' and not S.focus)
    keys.KP_ENTER()
    assert(S.focus and S.panel=='more' and not S.fullscreen)
    for i=1,24 do
      if S.focus=='panel:help' then break end
      keys.DOWN()
    end
    assert(S.focus=='panel:help' and S.scroll>0)
    local offset=S.scroll
    keys.ENTER()
    assert(S.panel=='help' and S.parent)
    keys.ESC()
    assert(S.panel=='more' and S.scroll==offset and S.focus=='panel:help')
    keys.ESC()
    assert(not S.panel and S.focus=='bar:more')
    keys.mouse_move()
    assert(not S.focus)
    S.focus='bar:more'
    keys.ENTER()
    local native=mp.get_property_native
    local mouse={x=(W.panel.x+5)*D.scale,y=(W.panel.y+5)*D.scale}
    mp.get_property_native=function(name, ...)
      if name=='mouse-pos' then return mouse end
      return native(name, ...)
    end
    click()
    assert(S.panel=='more')
    mouse.x=1
    click()
    assert(not S.panel)
    mp.get_property_native=native
    panels.open('more')
    screen.draw()
    S.focus='panel:speed'
    keys.ENTER()
    assert(S.panel=='speed' and S.parent)
    keys.RIGHT()
    keys.DOWN()
    assert(S.focus=='panel:rate4')
    keys.ENTER()
    assert(not S.panel and S.speed==1.5 and S.toast.text:find('1,5×',1,true))
    panels.open('speed')
    keys.RIGHT()
    keys.RIGHT()
    keys.ENTER()
    assert(S.speed==1 and B.read('status.json').speed==1)
    S.focus=nil
    mp.set_property_bool('mute',true)
    require('actions').set_volume(42)
    assert(not mp.get_property_bool('mute') and mp.get_property_number('volume')==42)
    mp.set_property_bool('mute',true)
    local A=require 'actions'
    A.volume(-5)
    assert(mp.get_property_bool('mute') and S.volume==37)
    A.volume(5)
    assert(not mp.get_property_bool('mute') and S.volume==42)
    panels.open('lines')
    require('panel_lines').type(string.rep('x',60))
    screen.draw()
    assert(not overlay.data:find(string.rep('x',45),1,true))
    S.focus='panel:clear'
    keys.ENTER()
    assert(overlay.data:find('Escribe parte de la frase',1,true))
    keys.ENTER()
    assert(S.panel=='tracks')
    panels.open('diagnosis')
    for i=1,13 do keys.TAB() end
    assert(S.focus=='panel:metric15' and S.scroll>0)
    panels.open('tracks')
    local draw=panels.draw
    local rows={}
    for i=1,12 do rows[i]=W.fact('Pista',tostring(i)) end
    rows[13]=W.stepper('panel:sync','Sincronía','0',function()end)
    panels.draw=function() W.list(410,'Pistas',rows,panels.close) end
    keys.TAB()
    assert(S.focus=='panel:sync:less' and S.scroll>0)
    keys.TAB()
    assert(S.focus=='panel:sync:more')
    panels.close()
    panels.draw=draw
    local window=require 'window'
    window.fullscreen()
    assert(B.read('window.json').fullscreen and not B.read('window.json').floating)
    screen.draw()
    for _,b in ipairs(W.hits) do assert(not b.id:find('^window:')) end
    window.float()
    assert(B.read('window.json').floating)
    window.drag()
    assert(B.read('window.json').action=='drag')
    window.float()
    assert(B.read('window.json').fullscreen and not B.read('window.json').floating)
    window.fullscreen()
    assert(not B.read('window.json').fullscreen)
    window.minimize()
    assert(B.read('window.json').action=='minimize')
    window.maximize()
    assert(B.read('window.json').action=='maximize')
    B.write('verified.json',{skin=B.cfg.skin})
    mp.commandv('quit')
  `,
      )
      for (const skin of Object.keys(skins)) {
        writeFileSync(
          join(dir, 'session.json'),
          JSON.stringify({
            title: 'Serie internacional · 星空と月',
            label: 'T2 E7',
            path: 'test.mp4',
            opts: { ...defaults, skin, queue: [], episodes: [], next: { id: 8, label: 'Episodio 8' } },
          }),
        )
        const proc = spawnSync(
          mpv,
          [
            '--no-config',
            '--no-terminal',
            '--no-osc',
            '--vo=null',
            '--ao=null',
            '--force-window=no',
            '--idle=yes',
            '--load-scripts=no',
            '--log-file=run.log',
            '--script=candy',
          ],
          { cwd: dir, windowsHide: true, timeout: 4500 },
        )
        const tail = () =>
          readFileSync(join(dir, 'run.log'), 'utf8')
            .split('\n')
            .filter((line) => line.includes('candy]'))
            .slice(-15)
            .join('\n')
        assert.equal(proc.status, 0, tail())
        assert.equal(JSON.parse(readFileSync(join(dir, 'verified.json'), 'utf8')).skin, skin)
      }
    } finally {
      rmSync(dir, { recursive: true, force: true })
    }
  },
)
