import { test } from 'node:test'
import assert from 'node:assert/strict'
import { locales } from './texts.mjs'
import { speak } from '../src/lib/i18n.ts'
import { changed, reportText } from '../src/lib/report.ts'
import { clone, defaults } from '../src/lib/settings.ts'

const report = {
  system: 'Windows 11 25H2 (26200)',
  webview: '143.0.1',
  cards: '',
  mpv: true,
  size: 909312,
  library: { series: 3, episodes: 40, unsure: 1, missing: 0, folders: 2, remote: 1, offline: 0 },
  copies: [1798000000000, 1797000000000],
  lists: [],
  errors: [
    {
      at: 1798000000000,
      times: 3,
      version: '0.7.0',
      text: 'scan.offline: No se pudo acceder a {name}.',
    },
    { at: 1797000000000, times: 1, version: '0.6.0', text: 'TypeError: x\n    at a (index.js:1:2)' },
  ],
}

test('el informe solo enumera los ajustes que se cambiaron', () => {
  assert.deepEqual(changed(clone(defaults), defaults), [])
  const settings = clone(defaults)
  settings.speed = 1.5
  settings.controls = ['next']
  settings.keys.search = 'Ctrl+f'
  assert.deepEqual(changed(settings, defaults).sort(), [
    'controls: ["next"]',
    'keys.search: "Ctrl+f"',
    'speed: 1.5',
  ])
})
test('el informe reúne el equipo, la biblioteca y los errores en ambos idiomas', () => {
  // Neither the name, the photo nor the server of the rooms belong in a report.
  const mine = { roomName: 'Ana', roomPhoto: '/9j/4AAQ', roomServer: 'rooms.example.org' }
  const settings = { ...clone(defaults), ...mine }
  const about = { version: '0.7.0', settings, now: 1798000000000 }
  const text = reportText(report, about)
  assert.match(text, /^Candyplay 0\.7\.0\n/)
  assert.match(text, /\n {2}Tarjeta gráfica: No hay\n/)
  assert.match(text, /\n {2}Episodios: 40\n/)
  assert.match(text, /\n {2}Tamaño: 0,9 MB\n/)
  assert.match(text, /, 0\.7\.0, 3 veces\n {2}scan\.offline: No se pudo acceder a \{name\}\.\n/)
  assert.match(text, /, 0\.6\.0\n {2}TypeError: x\n {6}at a \(index\.js:1:2\)\n$/)
  assert.match(text, /\nAjustes cambiados\n {2}No hay\n/)

  speak('en', locales)
  const closed = reportText({ ...report, library: null, copies: [], errors: [] }, about)
  assert.match(closed, /\nLibrary\n {2}Cannot be read\n/)
  assert.match(closed, /\nRecent errors\n {2}None\n$/)
  speak('es', locales)
})
