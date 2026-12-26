import { test } from 'node:test'
import assert from 'node:assert/strict'
import { existsSync, mkdtempSync, writeFileSync, readFileSync, rmSync, cpSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { tmpdir } from 'node:os'
import { spawnSync } from 'node:child_process'
import { locales } from './texts.mjs'
import { defaults, skins } from '../src/lib/settings.ts'
import { tuning } from '../src/lib/tuning.ts'
import { run, skip } from './lua.mjs'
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
    local chosen=B.cfg.controls
    local every={'next','smooth','speed','full','shot','list','float'}
    for _,controls in ipairs({chosen,every}) do
    B.cfg.controls=controls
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
        -- Cada escalador muestra sus opciones, y Lossless Scaling las suyas
        for _,case in ipairs({{'scale','fsr'},{'tune','fsr'},{'tune','sgsr'},{'tune','anime4k'},{'lsfg'},{'smooth'}}) do
          require('scaler').wanted=case[2] or 'off'
          panels.open(case[1])
          screen.draw()
          assert(S.panel==case[1])
          local box=W.panel
          assert(box.x>=0 and box.x+box.w<=D.w and box.y+box.h<=D.h, case[1]..' no cabe en '..width..'/'..size)
          local count=0
          for _,b in ipairs(W.hits) do
            if b.id:find('^panel:') then
              count=count+1
              if b.w>0 then assert(b.x>=box.x and b.x+b.w<=box.x+box.w and b.y+b.h<=box.y+box.h, b.id..' fuera del panel') end
            end
          end
          assert(count>=6 and (case[1]~='smooth' or D.h<=420 or count==9), case[1]..' tiene '..count..' controles')
          panels.close()
        end
        require('scaler').wanted='off'
      end
    end
    end
    -- Los botones elegidos solo desaparecen cuando no caben.
    local function bar_at(width,height,controls)
      w,h,B.cfg.size,B.cfg.controls=width,height,100,controls
      S.last=B.now()
      screen.draw()
      local ids={}
      for _,b in ipairs(W.hits) do ids[b.id]=true end
      return ids
    end
    for _,width in ipairs({1280,1920}) do
      local ids=bar_at(width,width*9/16,every)
      for _,name in ipairs({'next','speed','full','shot','list','float'}) do assert(ids['bar:'..name], 'Falta '..name) end
      assert(ids['bar:fluid'] or ids['bar:original'], 'Falta Fluidez')
    end
    local compact=bar_at(900,506,chosen)
    assert(compact['bar:fluid'] or compact['bar:original'], 'Falta Fluidez en la barra compacta')
    B.cfg.size=115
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
    local native=mp.get_property_native
    local mouse={x=340,y=230,hover=true}
    mp.get_property_native=function(name, ...)
      if name=='mouse-pos' then return mouse end
      return native(name, ...)
    end
    local function move(y)
      mouse.y=y
      screen.draw()
      keys.mouse_move()
      screen.draw()
    end
    move(230)
    assert(not screen.visible, 'El centro del vídeo debe quedar despejado')
    move(440)
    assert(screen.visible, 'Acercarse al borde debe revelar los controles')
    mp.get_property_native=native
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
    -- Sin moverse por el panel, el primer Esc también devuelve el foco y el segundo no cierra el vídeo.
    local quits=0
    local quit=S.quit
    S.quit=function() quits=quits+1 end
    for _,id in ipairs({'bar:more','bar:tracks'}) do
      S.focus=id
      screen.draw()
      keys.ENTER()
      assert(S.panel and not S.focus)
      keys.ESC()
      assert(not S.panel and S.focus==id)
      keys.ESC()
      assert(not S.focus and quits==0)
    end
    S.quit=quit
    S.focus='bar:more'
    keys.mouse_move()
    assert(not S.focus)
    S.focus='bar:more'
    screen.draw()
    keys.ENTER()
    mouse={x=(W.panel.x+5)*D.scale,y=(W.panel.y+5)*D.scale}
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
    A.set_volume(0)
    A.mute()
    assert(S.toast.text=='Silenciado')
    A.mute()
    assert(S.toast.text=='Volumen  0 %')
    A.set_volume(42)
    -- La ayuda de los botones de la ventana no baja hasta «Saltar introducción».
    local bar=require 'bar'
    screen.draw()
    S.focus='window:close'
    for _,skip in ipairs({false,true}) do
      D.data={}
      bar.hint(true,skip)
      local text=table.concat(D.data,'|')
      local y=tonumber(text:match('pos%([%d.-]+,([%d.-]+)%)[^|]*Cerrar'))
      assert(y and y/D.scale<100, 'Ayuda lejos de su botón: '..tostring(y))
    end
    S.focus=nil
    -- El panel de pistas sin nombre explica por qué aparece y cuál se está oyendo.
    local tracks=require 'tracks'
    local ambiguous=tracks.ambiguous
    tracks.ambiguous=function()
      return {{id=1,type='sub',lang='spa',codec='ass',selected=true},{id=2,type='sub',lang='spa',codec='subrip'}}
    end
    for _,height in ipairs({460,360}) do
      h=height
      panels.open('doubt')
      screen.draw()
      assert((overlay.data:find('Hay 2 pistas en español',1,true)~=nil)==(D.h>420))
      assert(overlay.data:find('Español  ·  Pista 1',1,true) and overlay.data:find('En prueba  ·  ass',1,true))
      assert(overlay.data:find('Probar pista  ·  subrip',1,true))
      for _,b in ipairs(W.hits) do assert(b.w==0 or b.y+b.h<=D.h+1, b.id..' fuera del vídeo') end
      panels.close()
    end
    h=460
    tracks.ambiguous=ambiguous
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
    -- El contador no tapa el botón de volver ni los de la ventana flotante.
    require('fps').text=function() return '24 / 240' end
    S.fps=true
    for _,floating in ipairs({false,true}) do
      S.floating=floating
      S.last=B.now()
      screen.draw()
      local _,y=overlay.data:match('pos%(([%d.]+),([%d.]+)%)[^\\n]*24 / 240')
      assert(y, 'Falta el contador')
      for _,b in ipairs(W.hits) do
        if b.x<120 and b.y<120 then assert(b.y+b.h<=y-13+1, b.id..' bajo el contador') end
      end
    end
    S.floating,S.fps=false,false
    screen.draw()
    assert(not overlay.data:find('24 / 240',1,true))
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
            opts: {
              ...defaults,
              tuning,
              skin,
              queue: [],
              episodes: [],
              next: { id: 8, label: 'Episodio 8' },
            },
            lossless: true,
            texts: locales.es.player,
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
test('Los números, las teclas, los plurales y las pistas siguen el idioma elegido', { skip }, () => {
  const script = `
    local tracks = require 'tracks'
    B.write('result.json', {B.seconds(-0.5), B.rate(1.25), B.keyname('Ctrl+O'), B.keyname('Shift+PGUP'), B.keyname(''),
      B.t('list.videosAdded', {n=1}), B.t('list.videosAdded', {n=2}), tracks.label({lang='ja', type='audio'}),
      tracks.label({lang='es', type='sub', title='Signs'}), B.t('nada')})
  `
  assert.deepEqual(run(script), [
    '-0,5 s',
    '1,25×',
    'Ctrl+Mayús+O',
    'Mayús+Re Pág',
    'Sin tecla',
    '1 vídeo añadido a la cola',
    '2 vídeos añadidos a la cola',
    'Japonés',
    'Español · Solo carteles y canciones',
    'nada',
  ])
  assert.deepEqual(run(script, { language: 'en' }), [
    '-0.5 s',
    '1.25×',
    'Ctrl+Shift+O',
    'Shift+PgUp',
    'No key',
    '1 video added to the queue',
    '2 videos added to the queue',
    'Japanese',
    'Spanish · Signs & songs',
    'nada',
  ])
})
