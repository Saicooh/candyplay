// What the invitation page does in a browser. Its script runs here against a made-up document.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { runInNewContext } from 'node:vm'
import { page } from '../src/page.ts'

const { headers, body } = page('GET')
const html = new TextDecoder().decode(body)
const [, style] = /<style>(.*?)<\/style>/s.exec(html)
const [, script] = /<script>(.*?)<\/script>/s.exec(html)
const WINDOWS = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'
const LINK = 'https://rooms.example.org/r/ABCDEFGH#JKMNPQRS'

/** Opens the page. `state` is what the browser remembers from an earlier visit. */
function visit(link, { agent = WINDOWS, languages = ['es-ES'], state = null, clipboard } = {}) {
  const url = new URL(link)
  const opened = []
  const copied = []
  const elements = {}
  for (const [tag, id] of html.matchAll(/<[^>]* id="(\w+)"[^>]*>/g))
    elements[id] = {
      hidden: tag.includes(' hidden'),
      textContent: '',
      click: () => opened.push(elements[id].href),
    }
  const history = { state, replaceState: (state) => (history.state = state) }
  const root = {}
  const listeners = {}
  let reloads = 0
  runInNewContext(script, {
    document: { documentElement: root, getElementById: (id) => elements[id] },
    location: { pathname: url.pathname, hash: url.hash, host: url.host, reload: () => reloads++ },
    navigator: {
      userAgent: agent,
      languages,
      clipboard: { writeText: clipboard ?? (async (text) => void copied.push(text)) },
    },
    getSelection: () => ({ selectAllChildren: (element) => (elements.selected = element) }),
    addEventListener: (name, listener) => (listeners[name] = listener),
    history,
  })
  return { elements, opened, copied, history, root, listeners, reloads: () => reloads }
}
const visible = ({ elements }) =>
  ['ready', 'here', 'elsewhere', 'broken'].filter((id) => !elements[id].hidden)

test('the page only allows its own script and style, and points nowhere else', () => {
  const policy = headers['Content-Security-Policy']
  const sha = (text) => createHash('sha256').update(text).digest('base64')
  assert.deepEqual(policy.split('; '), [
    "default-src 'none'",
    `script-src 'sha256-${sha(script)}'`,
    `style-src 'sha256-${sha(style)}'`,
    // The icon is in the document, and the frame can only open Candyplay.
    'img-src data:',
    'frame-src candyplay:',
    "base-uri 'none'",
    "form-action 'none'",
    "frame-ancestors 'none'",
  ])
  assert.doesNotMatch(html, /\son\w+=|\sstyle=|\ssrc=/)
  const addresses = [...html.matchAll(/https?:\/\/[^"\s]+/g)].map(([address]) => address)
  assert.deepEqual(
    [...new Set(addresses)],
    ['http://www.w3.org/2000/svg', 'https://github.com/Saicooh/candyplay/releases/latest'],
  )
  assert.doesNotMatch(script, /fetch|XMLHttp|sendBeacon|WebSocket|import|https?:/)
  assert.ok(body.length < 10_000, `${body.length} bytes`)
})

test('it carries the logo of Candyplay', () => {
  const logo = readFileSync(new URL('../../public/candy.svg', import.meta.url), 'utf8').trim()
  assert.ok(html.includes(encodeURIComponent(logo)))
  assert.ok(html.includes(logo.replace('<svg', '<svg aria-hidden="true"')))
})

test('a good invitation opens Candyplay by itself, but only once', () => {
  const first = visit(LINK)
  const address = 'candyplay://join/rooms.example.org/ABCDEFGH#JKMNPQRS'
  assert.deepEqual(first.opened, [address])
  assert.deepEqual(visible(first), ['ready', 'here'])
  assert.equal(first.elements.code.textContent, 'ABCD-EFGH-JKMN-PQRS')

  const reloaded = visit(LINK, { state: first.history.state })
  assert.deepEqual(reloaded.opened, [])
  assert.equal(reloaded.elements.open.href, address, 'the button is still there')
  // The browser doesn't load the page again when only the end of the link changes.
  first.listeners.hashchange()
  assert.equal(first.reloads(), 1)
})

test('the address keeps the port of a server that has one', () => {
  const { opened } = visit('http://localhost:8787/r/ABCDEFGH/?from=chat#JKMNPQRS')
  assert.deepEqual(opened, ['candyplay://join/localhost:8787/ABCDEFGH#JKMNPQRS'])
})

test('anything but a whole invitation is explained, and opens nothing', () => {
  for (const end of [
    '',
    'ABCDEFGH',
    'ABCDEFGH#',
    'ABCDEFGH#JKMNPQR',
    'ABCDEFGH#JKMNPQRST',
    'ABCDEFG#JKMNPQRS',
    // Neither 0, 1, I, L and O nor small letters are in the alphabet.
    'ABCDEFG0#JKMNPQRS',
    'ABCDEFGH#JKMNPQRL',
    'abcdefgh#jkmnpqrs',
    'ABCDEFGH%23JKMNPQRS',
    'ABCDEFGH#JKMNPQRS%0A',
    'ABCDEFGH#"><b>JKMN',
    'ABCDEFGH/x#JKMNPQRS',
  ]) {
    const broken = visit(`https://rooms.example.org/r/${end}`)
    assert.deepEqual([visible(broken), broken.opened], [['broken'], []], end)
  }
})

test('outside Windows it gives the code and does not try to open anything', () => {
  for (const agent of [
    'Mozilla/5.0 (Linux; Android 15; Pixel 9)',
    'Mozilla/5.0 (iPhone; CPU iPhone OS 19_0 like Mac OS X)',
    'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)',
  ]) {
    const phone = visit(LINK, { agent })
    assert.deepEqual([visible(phone), phone.opened], [['ready', 'elsewhere'], []])
    assert.equal(phone.elements.code.textContent, 'ABCD-EFGH-JKMN-PQRS')
  }
})

test('it speaks Spanish or English, whichever the browser prefers', () => {
  for (const [languages, expected] of [
    [['es-MX', 'en'], 'es'],
    [['en-GB', 'es'], 'en'],
    [['ca', 'es-ES', 'en'], 'es'],
    [['ja'], 'en'],
    [['est'], 'en'],
    [[], 'en'],
  ]) {
    const { root } = visit(LINK, { languages })
    assert.deepEqual([root.lang, root.className], [expected, expected], String(languages))
  }
  // Every text is in both, always in the same order.
  const texts = [...html.matchAll(/<(?:p|span) lang="(\w+)"/g)].map(([, language]) => language)
  assert.ok(texts.length > 10)
  assert.deepEqual(
    texts,
    texts.map((_, i) => (i % 2 ? 'en' : 'es')),
  )
})

test('the code can be copied, or picked by hand if the browser refuses', async () => {
  const { elements, copied } = visit(LINK)
  await elements.copy.onclick()
  assert.deepEqual([copied, elements.copied.textContent], [['ABCD-EFGH-JKMN-PQRS'], 'Código copiado'])

  const refused = visit(LINK, { languages: ['en'], clipboard: () => Promise.reject(new Error('no')) })
  await refused.elements.copy.onclick()
  assert.equal(refused.elements.selected, refused.elements.code)
  assert.match(refused.elements.copied.textContent, /by hand/)
})
