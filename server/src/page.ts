/**
 * What a browser shows for an invitation link, `/r/<code>#<secret>`. It is the same document for every room.
 *
 * Browsers never send what comes after `#`, so only the script in here sees the secret. It gives it to nobody but
 * Candyplay: no other link on the page carries it, and the policy below keeps the page from contacting anyone.
 */
import { createHash } from 'node:crypto'
import { ALPHABET } from './protocol.ts'

export const PAGE = /^\/r(\/[^/]*)?\/?$/

/** `public/candy.svg`. */
const LOGO =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 44 44"><g fill="#fc548d" transform="rotate(-30 22 22)"><path d="M9 17 4 13Q2 12 2 15V29Q2 32 4 31L9 27Q7.5 22 9 17 M35 17 40 13Q42 12 42 15V29Q42 32 40 31L35 27Q36.5 22 35 17"/><circle cx="22" cy="22" r="11.6"/></g><path fill="white" d="M19 16.8Q19 16 20 16.6L28 21.3Q29 22 28 22.7L20 27.4Q19 28 19 27.2Z"/></svg>'

const STYLE = `
:root {
  color-scheme: dark light;
  --bg: #111116; --panel: #1a1a20; --control: #26262d; --line: #313139;
  --fg: #f9f8fb; --soft: #c1c1cb; --pink: #ff79a6; --link: #ff8fb4;
}
@media (prefers-color-scheme: light) {
  :root {
    --bg: #fcfbfc; --panel: #fff; --control: #f1eff2; --line: #e3e1e6;
    --fg: #19181f; --soft: #4e4c58; --link: #c12058;
  }
}
* { box-sizing: border-box; margin: 0 }
[hidden], .es [lang=en], .en [lang=es] { display: none !important }
[lang] { display: block }
/* Without the script, both languages show. */
:root:not([class]) [lang] + [lang] { margin-top: .6rem }
p { text-wrap: balance }
body {
  min-height: 100vh; min-height: 100dvh; padding: 1.25rem; display: grid; place-items: center;
  font: 1rem/1.5 'Segoe UI', system-ui, sans-serif; color: var(--soft);
  background: radial-gradient(44rem 26rem at 50% -6rem, #ff79a62e, transparent) var(--bg) no-repeat;
}
main {
  width: 100%; max-width: 27rem; padding: 2rem 1.75rem 1.6rem; display: grid; gap: 1.25rem; text-align: center;
  background: var(--panel); border: 1px solid var(--line); border-radius: 1.75rem;
}
main > svg { width: 5rem; margin: 0 auto -.4rem }
h1 { font-size: 1.6rem; line-height: 1.2; letter-spacing: -.03em; color: var(--fg); text-wrap: balance }
section, #here { display: grid; gap: 1.1rem }
.open, button { font: 600 1rem 'Segoe UI', system-ui, sans-serif; border: 0; border-radius: 999px; cursor: pointer }
.open { padding: .9rem 1.4rem; font-size: 1.1rem; background: var(--pink); color: #111116; text-decoration: none }
.code {
  display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: .5rem;
  padding: .55rem; background: var(--bg); border: 1px solid var(--line); border-radius: 1.4rem;
}
code {
  flex: 1 0 auto; padding: .3rem .4rem; user-select: all; white-space: nowrap; color: var(--fg);
  font: 600 clamp(1rem, 4.7vw, 1.2rem) Consolas, ui-monospace, monospace;
}
button { min-height: 2.75rem; padding: 0 1.15rem; background: var(--control); color: var(--fg) }
[role=status]:empty { display: none }
footer { padding-top: 1.1rem; border-top: 1px solid var(--line); font-size: .9rem }
footer a { display: inline-block; padding: .4rem; font-weight: 600; color: var(--link) }
:focus-visible { outline: 3px solid var(--link); outline-offset: 3px }
.open:hover, button:hover { filter: brightness(1.08) }
@media (prefers-reduced-motion: no-preference) {
  .open, button { transition: filter .15s, transform .15s }
  .open:active, button:active { transform: scale(.97) }
  main > svg { animation: arrive .5s cubic-bezier(.3, 1.5, .5, 1) }
  @keyframes arrive { from { transform: rotate(-25deg) scale(.7) } }
}
`

const SCRIPT = `
const $ = (id) => document.getElementById(id)
const language = navigator.languages.find((l) => /^e[ns]\\b/.test(l))?.slice(0, 2) ?? 'en'
document.documentElement.lang = document.documentElement.className = language
// Another invitation in the same tab changes only what comes after the #, and that alone loads nothing.
addEventListener('hashchange', () => location.reload())

const invitation = /^\\/r\\/([${ALPHABET}]{8})\\/?#([${ALPHABET}]{8})$/.exec(location.pathname + location.hash)
$(invitation ? 'ready' : 'broken').hidden = false
if (invitation) {
  const [, code, secret] = invitation
  $('code').textContent = (code + secret).match(/.{4}/g).join('-')
  $('copy').onclick = async () => {
    let said = { es: 'Código copiado', en: 'Code copied' }
    try {
      await navigator.clipboard.writeText($('code').textContent)
    } catch {
      getSelection().selectAllChildren($('code'))
      said = { es: 'No se pudo copiar. Hazlo a mano.', en: 'It could not be copied. Do it by hand.' }
    }
    $('copied').textContent = said[language]
  }
  if (/Windows/.test(navigator.userAgent)) {
    $('here').hidden = false
    $('open').href = 'candyplay://join/' + location.host + '/' + code + '#' + secret
    // Only once: a reload, or a browser that brings back its tabs, must not open Candyplay again.
    if (history.state !== 'opened') {
      history.replaceState('opened', '')
      $('open').click()
    }
  } else $('elsewhere').hidden = false
}
`

// The frame is where Candyplay's address opens. Without the app installed, some browsers would leave the page for an error.
const HTML = `<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width">
<title>Candyplay</title>
<meta name="theme-color" content="#ff79a6">
<meta name="description" content="Entra con Candyplay desde tu PC. Join from your PC with Candyplay.">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Candyplay">
<meta property="og:title" content="Te han invitado a ver anime en grupo">
<meta property="og:description" content="Entra con Candyplay desde tu PC. Join from your PC with Candyplay.">
<link rel="icon" href="data:image/svg+xml,${encodeURIComponent(LOGO)}">
<style>${STYLE}</style>
</head>
<body>
<main>
${LOGO.replace('<svg', '<svg aria-hidden="true"')}
<h1>
  <span lang="es">Te han invitado a ver anime en grupo</span>
  <span lang="en">You’re invited to watch anime together</span>
</h1>
<noscript>
  <p lang="es">Sin JavaScript, esta página no puede leer la invitación. Abre Candyplay y pega allí el enlace entero.</p>
  <p lang="en">Without JavaScript, this page can’t read the invitation. Open Candyplay and paste the whole link there.</p>
</noscript>
<section id="broken" hidden>
  <p lang="es">A este enlace le falta una parte o tiene algo mal. Cópialo entero, hasta el final, o pide que te lo envíen otra vez.</p>
  <p lang="en">Part of this link is missing or wrong. Copy all of it, to the very end, or ask for it again.</p>
</section>
<section id="ready" hidden>
  <div id="here" hidden>
    <p>
      <span lang="es">Candyplay se abre con la invitación. Si el navegador te pregunta, acepta.</span>
      <span lang="en">Candyplay opens with the invitation. If your browser asks, accept.</span>
    </p>
    <a id="open" class="open" target="app">
      <span lang="es">Abrir en Candyplay</span>
      <span lang="en">Open in Candyplay</span>
    </a>
    <p>
      <span lang="es">También puedes escribir este código en Candyplay:</span>
      <span lang="en">You can also type this code in Candyplay:</span>
    </p>
  </div>
  <p id="elsewhere" hidden>
    <span lang="es">Candyplay funciona en Windows. Abre este enlace en tu PC o escribe allí este código:</span>
    <span lang="en">Candyplay runs on Windows. Open this link on your PC, or type this code there:</span>
  </p>
  <div class="code">
    <code id="code"></code>
    <button id="copy" type="button">
      <span lang="es">Copiar</span>
      <span lang="en">Copy</span>
    </button>
  </div>
  <p id="copied" role="status"></p>
</section>
<footer>
  <p lang="es">Candyplay es un reproductor de anime gratuito para Windows. En una sala, cada persona usa su propia copia del episodio.</p>
  <p lang="en">Candyplay is a free anime player for Windows. In a room, everyone uses their own copy of the episode.</p>
  <a href="https://github.com/Saicooh/candyplay/releases/latest" target="_blank" rel="noopener noreferrer">
    <span lang="es">Descargar Candyplay</span>
    <span lang="en">Download Candyplay</span>
  </a>
</footer>
</main>
<iframe name="app" title="Candyplay" hidden></iframe>
<script>${SCRIPT}</script>
</body>
</html>
`

const sha256 = (text: string) => createHash('sha256').update(text).digest('base64')
const BODY = new TextEncoder().encode(HTML)
const TAG = `"${sha256(HTML)}"`
const HEADERS = {
  ETag: TAG,
  'Cache-Control': 'max-age=3600',
  'Content-Type': 'text/html; charset=utf-8',
  'Content-Security-Policy': [
    "default-src 'none'",
    `script-src 'sha256-${sha256(SCRIPT)}'`,
    `style-src 'sha256-${sha256(STYLE)}'`,
    'img-src data:',
    'frame-src candyplay:',
    "base-uri 'none'",
    "form-action 'none'",
    "frame-ancestors 'none'",
  ].join('; '),
  'Referrer-Policy': 'no-referrer',
  'X-Content-Type-Options': 'nosniff',
  'X-Frame-Options': 'DENY',
  'X-Robots-Tag': 'noindex',
}
const WHOLE = { ...HEADERS, 'Content-Length': String(BODY.length) }

/** The answer to a request for that page. `known` is its `If-None-Match`. */
export function page(method: string | undefined, known: string | null | undefined) {
  if (method !== 'GET' && method !== 'HEAD')
    return { status: 405, headers: { Allow: 'GET, HEAD' }, body: null }
  if (known?.includes(TAG)) return { status: 304, headers: HEADERS, body: null }
  return { status: 200, headers: WHOLE, body: method === 'GET' ? BODY : null }
}
