// Regenerate the offline walkthrough with "node scripts/guide.mjs" after changing its labels.
import { mkdir, readFile } from 'node:fs/promises'
import sharp from 'sharp'

const output = 'public/guide'
await mkdir(output, { recursive: true })
const title = 'Azumanga Daioh!'
const w = 900,
  h = 364
const width = w * 2,
  height = h * 2
const pink = '#ff85aa',
  white = '#faf9ff'
const box = (x, y, width, height, fill, r = 13, stroke = 'none') =>
  `<rect x="${x}" y="${y}" width="${width}" height="${height}" rx="${r}" fill="${fill}" stroke="${stroke}" stroke-width="2"/>`
const label = (x, y, text, size = 23, fill = white, bold = true) =>
  `<text x="${x}" y="${y}" font-family="Segoe UI, sans-serif" font-size="${size}" font-weight="${bold ? 700 : 400}" fill="${fill}">${text}</text>`
const line = (d, stroke = white, width = 3) =>
  `<path d="${d}" fill="none" stroke="${stroke}" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round"/>`
const path = (d, fill) => `<path d="${d}" fill="${fill}"/>`
const dot = (x, y, r, fill) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${fill}"/>`
const pos = (x, y, art, scale = 1) => `<g transform="translate(${x} ${y}) scale(${scale})">${art}</g>`
const gradient = (id, colors, x = 0) =>
  `<linearGradient id="${id}" x2="${x}" y2="${1 - x}">${colors.map((c, i) => `<stop offset="${i / (colors.length - 1)}" stop-color="${c}"/>`).join('')}</linearGradient>`
const play = path('M0 0 L18 11 0 22Z', '#191824')
const check = line('M0 9 7 16 21 1', '#89e5c6', 3.5)
const plus = line('M0 4 Q0 1 3 1 H10 L14 5 H24 V21 H0Z M12 9 V17 M8 13 H16', '#181620', 2.5)
const folder =
  path('M0 19Q0 0 19 0H77L99 21H191Q210 21 210 40V137H0Z', '#ce5c96') +
  box(11, 35, 188, 92, '#fff3fb', 9) +
  box(17, 44, 174, 87, '#ffdfed', 9) +
  path('M-6 72Q-8 54 12 54H198Q218 54 216 72L205 155Q204 172 186 172H24Q6 172 5 155Z', 'url(#folder)') +
  dot(105, 109, 32, '#fff3fb') +
  pos(98, 97, path('M0 0L20 12 0 24Z', '#dd5684'))
const cursor = (x, y, t) => {
  const travel = (1 - Math.cos(Math.PI * Math.min(t / 16, 1))) / 2
  const fade = Math.min(1, (31 - t) / 5)
  const ring =
    t >= 16 && t < 23
      ? `<circle cx="0" cy="0" r="${(t - 15) * 5}" stroke="#ff86b0" stroke-width="3" fill="none" opacity="${(23 - t) / 7}"/>`
      : ''
  return `<g opacity="${fade}">${pos(
    x + 142 * (1 - travel),
    y + 66 * (1 - travel),
    ring +
      '<path d="M0 0L4 33 12 25 20 40 27 36 19 22 31 21Z" fill="white" stroke="#161322" stroke-width="2" stroke-linejoin="round"/>',
    t === 16 || t === 17 ? 0.85 : 1,
  )}</g>`
}
const templates = {
  folder(t, l) {
    const added = t >= 19
    return (
      box(0, 0, w, h, 'url(#bg)', 0) +
      pos(80, 78, folder) +
      label(77, 293, title, 27) +
      box(350, 34, 494, 296, '#201e2b', 18, '#484054') +
      label(555, 103, title, 27) +
      label(
        556,
        144,
        l.format.tag.replace('{season}', '1').replace('{episode}', '2') + '   ·   24:00',
        22,
        '#d3ccd9',
        false,
      ) +
      pos(
        374,
        186,
        box(0, 0, 41, 34, '#3d344b', 6) +
          pos(15, 9, path('M0 0 L13 8 0 16Z', pink)) +
          label(54, 25, title + ' - S01E02.mkv', 22, white, false) +
          (added ? pos(417, 9, check) : ''),
      ) +
      line('M374 232H818', '#393745', 2) +
      (added
        ? label(
            382,
            287,
            l.counts.videos.one.replace('{n}', '1') + '  ·  ' + l.places.library,
            23,
            '#89e5c6',
          )
        : box(374, 249, 263, 57, white, 10) +
          pos(401, 266, plus) +
          label(440, 286, l.common.addFolder, 22, '#181620')) +
      cursor(566, 286, t)
    )
  },
  resume(t, l) {
    const playing = t >= 19
    const progress = playing ? (t - 19) / 12 : 0
    return (
      (playing
        ? box(0, 278, w, 86, '#11101bba', 0) +
          box(34, 290, 832, 5, '#ffffff66', 2) +
          box(34, 290, 285 + progress, 5, pink, 2) +
          pos(44, 315, line('M0 0V20 M11 0V20', white, 5)) +
          label(85, 333, '08:' + (14 + Math.floor(progress)) + '   /   24:00', 21, white, false)
        : label(72, 105, title, 46) +
          label(
            75,
            157,
            l.format.season.replace('{n}', '1') + '    ' + l.format.episode.replace('{n}', '2'),
            24,
          ) +
          box(76, 190, 225, 6, '#ffffff66', 3) +
          box(76, 190, 77, 6, pink, 3) +
          label(320, 200, '08:14   /   24:00', 20, white, false) +
          box(75, 236, 201, 61, white, 11) +
          pos(105, 255, play) +
          label(143, 275, l.actions.resume, 23, '#191824')) + cursor(231, 274, t)
    )
  },
  explore(t, l) {
    const saved = t >= 19
    return (
      box(0, 0, w, h, 'url(#bg)', 0) +
      label(388, 90, l.places.explore + '   /   AniList', 23, '#e4b6dc', false) +
      label(386, 157, title, 43) +
      label(
        389,
        199,
        'TV   ·   ' + l.counts.episodes.other.replace('{n}', '26') + '   ·   2002',
        23,
        '#ded7e6',
        false,
      ) +
      (saved
        ? box(388, 233, 320, 61, '#30303d', 11) +
          pos(415, 254, check) +
          label(450, 271, l.discovery.remove, 21)
        : box(388, 233, 320, 61, white, 11) +
          pos(416, 251, line('M0 0 H17 V23 L8.5 17 0 23Z', '#191824', 2.5)) +
          label(453, 271, l.discovery.add, 22, '#191824')) +
      cursor(653, 271, t)
    )
  },
}
const defs =
  gradient('bg', ['#16131f', '#342540', '#191928'], 1) + gradient('folder', ['#ff9cbf', '#fc5686'])
for (const lang of ['es', 'en']) {
  const l = JSON.parse(await readFile('locales/' + lang + '.json', 'utf8'))
  for (const [name, render] of Object.entries(templates)) {
    const file = output + '/' + name + '-' + lang
    const frames = []
    for (let t = 0; t < 32; t++) {
      const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${w} ${h}"><defs>${defs}</defs>${render(t, l)}</svg>`
      const img = sharp(Buffer.from(svg)).ensureAlpha()
      if (t === 13)
        await img
          .clone()
          .webp({ lossless: true, effort: 6 })
          .toFile(file + '-still.webp')
      frames.push(await img.raw().toBuffer())
    }
    await sharp(Buffer.concat(frames), {
      raw: { width, height: height * frames.length, pageHeight: height, channels: 4 },
    })
      .webp({
        nearLossless: true,
        quality: 40,
        minSize: true,
        loop: 0,
        delay: frames.map((_, i) => (i === 0 ? 600 : i === 31 ? 1400 : 60)),
      })
      .toFile(file + '.webp')
  }
}
