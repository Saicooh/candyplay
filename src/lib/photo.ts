/** The same limits as in `room/photo.rs`. The server passes it on in up to 16 messages of the chat. */
export const SIDE = 320
export const BYTES = 16320
const FILE = 30_000_000

export const validPhoto = (text: unknown): text is string =>
  typeof text === 'string' && text.length <= (BYTES / 3) * 4 && /^\/9j\/[A-Za-z0-9+/]+={0,2}$/.test(text)

/** Crop to a square and make it light enough. It never leaves the computer as it was. */
export async function shrink(file: Blob): Promise<string> {
  if (file.size > FILE) throw new Error('large')
  let source: ImageBitmap | HTMLCanvasElement = await createImageBitmap(file)
  const square = (side: number, from: ImageBitmap | HTMLCanvasElement) => {
    const canvas = document.createElement('canvas')
    canvas.width = canvas.height = side
    const pen = canvas.getContext('2d')!
    pen.imageSmoothingQuality = 'high'
    pen.fillStyle = 'white'
    pen.fillRect(0, 0, side, side)
    const cut = Math.min(from.width, from.height)
    pen.drawImage(from, (from.width - cut) / 2, (from.height - cut) / 2, cut, cut, 0, 0, side, side)
    return canvas
  }
  // By halves, so that a large picture doesn't end up with jagged edges.
  let side = Math.min(1024, source.width, source.height)
  while (side > SIDE * 2) {
    source = square(side, source)
    side = Math.round(side / 2)
  }
  const own = Math.min(source.width, source.height)
  for (const size of [SIDE, 256, 192, 128]) {
    const canvas = square(Math.min(size, own), source)
    for (let quality = 0.9; quality > 0.45; quality -= 0.06) {
      const text = canvas.toDataURL('image/jpeg', quality).split(',')[1]
      if (validPhoto(text)) return text
    }
  }
  throw new Error('large')
}
