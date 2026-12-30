// node scripts/licenses.mjs <output>
import { execFileSync } from 'node:child_process'
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'

const read = (file) => readFileSync(file, 'utf8').replaceAll('\r\n', '\n').trim()
const notices = new Map()
function add(name, text) {
  const key = text.replace(/\s+/g, ' ')
  if (!notices.has(key)) notices.set(key, { names: [], text })
  notices.get(key).names.push(name)
}
function component(name, dir, license) {
  const files = readdirSync(dir, { withFileTypes: true }).filter(
    (f) => f.isFile() && /^(licen[cs]e|copying|notice|copyright|unlicense)/i.test(f.name),
  )
  for (const f of files) add(name, read(join(dir, f.name)))
  if (!files.length) add(name, `Licencia ${license}. El autor no incluye su texto en el paquete.`)
}

const shaders = 'src-tauri/src/player/shaders'
for (const f of readdirSync(shaders)) {
  const header = read(join(shaders, f)).split(/^(?=\/\/!|[^/\n])/m)[0]
  add(f, header.replace(/^\/\/ ?/gm, '').trim())
}

// The player's icons come from an npm package listed below. The emoji don't.
const emoji = read('src-tauri/src/player/lua/emoji.lua').match(/--\[\[\n(.*?)\n\]\]/s)
add('Fluent Emoji', emoji[1])

const { packages } = JSON.parse(read('package-lock.json'))
for (const [dir, p] of Object.entries(packages)) {
  if (dir && !p.dev && !p.optional) component(dir.split('node_modules/').pop() + ' ' + p.version, dir, p.license)
}

const args = ['metadata', '--format-version=1', '--locked', '--filter-platform=x86_64-pc-windows-msvc']
const cargo = JSON.parse(
  execFileSync('cargo', [...args, '--manifest-path=src-tauri/Cargo.toml'], { maxBuffer: 2 ** 28 }),
)
const crates = new Map(cargo.packages.map((p) => [p.id, p]))
const nodes = new Map(cargo.resolve.nodes.map((n) => [n.id, n]))
const seen = new Set([cargo.resolve.root])
for (const id of seen) {
  for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => !k.kind)) seen.add(d.pkg)
}
seen.delete(cargo.resolve.root)
for (const id of seen) {
  const { name, version, manifest_path, license } = crates.get(id)
  component(`${name} ${version}`, dirname(manifest_path), license)
}

const text = [...notices.values()].map((n) => n.names.join(', ') + '\n\n' + n.text)
writeFileSync(process.argv[2], text.join(`\n\n${'-'.repeat(72)}\n\n`) + '\n')
