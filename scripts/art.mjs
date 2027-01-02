// node scripts/art.mjs <originals> <output>
import { mkdirSync, readdirSync, statSync } from 'node:fs'
import { join, parse } from 'node:path'
import sharp from 'sharp'

const [from, to] = process.argv.slice(2)
// Avoid aliasing fine linework when the tutorial is shown on a 1x display.
const previews = new Map([
  ['azumanga-banner.jpg', 630],
  ['azumanga-ep02.jpg', 160],
  ['azumanga-cover.jpg', 206],
])
const time = (file) => statSync(file, { throwIfNoEntry: false })?.mtimeMs ?? 0
mkdirSync(to, { recursive: true })
await Promise.all(
  readdirSync(from)
    .filter((f) => /\.(jpg|png)$/.test(f))
    .map(async (f) => {
      const [source, target] = [join(from, f), join(to, parse(f).name + '.avif')]
      if (time(target) < time(source))
        await sharp(source)
          // Episode frames are only shown as thumbnails.
          .resize({ width: f.includes('-ep') ? 960 : undefined, withoutEnlargement: true })
          .avif({ quality: 50, effort: 6 })
          .toFile(target)
      const width = previews.get(f)
      if (width) {
        const preview = join(to, parse(f).name + '-small.avif')
        if (time(preview) < time(source))
          await sharp(source).resize(width).avif({ quality: 75, effort: 6 }).toFile(preview)
      }
    }),
)
