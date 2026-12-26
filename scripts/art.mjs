// Convierte las imágenes de ejemplo a AVIF. Uso: node scripts/art.mjs <originales> <destino>
import { mkdirSync, readdirSync, statSync } from 'node:fs'
import { join, parse } from 'node:path'
import sharp from 'sharp'

const [from, to] = process.argv.slice(2)
const time = (file) => statSync(file, { throwIfNoEntry: false })?.mtimeMs ?? 0
mkdirSync(to, { recursive: true })
await Promise.all(
  readdirSync(from)
    .filter((f) => /\.(jpg|png)$/.test(f))
    .map(async (f) => {
      const [source, target] = [join(from, f), join(to, parse(f).name + '.avif')]
      if (time(target) < time(source)) await sharp(source).avif({ quality: 50, effort: 6 }).toFile(target)
    }),
)
