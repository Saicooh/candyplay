// Write the update manifest and the release notes beside a signed installer.
// Usage: node scripts/release.mjs <folder>
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const [folder] = process.argv.slice(2)
const { version } = JSON.parse(readFileSync('package.json', 'utf8'))
const installers = readdirSync(folder).filter((name) => name.endsWith('-setup.exe'))
if (installers.length !== 1 || !installers[0].includes(`_${version}_`))
  throw new Error(`Se esperaba un instalador de la versión ${version}: ${installers.join(', ')}`)
const [installer] = installers

const sections = readFileSync('CHANGELOG.md', 'utf8').split(/^## /m)
const entry = sections.find((text) => text.startsWith(`${version} `))
const notes = entry ? entry.slice(entry.indexOf('\n')).trim() : ''

// Installed copies reject an update signed with any other key.
const signature = readFileSync(join(folder, `${installer}.sig`), 'utf8').trim()
const { pubkey } = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8')).plugins.updater
const keyId = (text) => {
  const line = Buffer.from(text, 'base64').toString().split('\n')[1]
  return Buffer.from(line, 'base64').toString('hex', 2, 10)
}
if (keyId(signature) !== keyId(pubkey))
  throw new Error('TAURI_SIGNING_PRIVATE_KEY no corresponde a la clave pública de tauri.conf.json')

const update = {
  signature,
  url: `https://github.com/Saicooh/candyplay/releases/download/v${version}/${installer}`,
}
const manifest = {
  version,
  notes,
  pub_date: new Date().toISOString(),
  // The updater looks for the installer type first and then for the platform alone.
  platforms: { 'windows-x86_64': update, 'windows-x86_64-nsis': update },
}
writeFileSync(join(folder, 'latest.json'), JSON.stringify(manifest, null, 2))
writeFileSync(join(folder, 'notes.md'), notes)
