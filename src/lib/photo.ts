/** The same limits as in `room/photo.rs`. The server passes it on in up to 16 messages of the chat. */
export const SIDE = 320
export const BYTES = 16320
const FILE = 30_000_000

export const validPhoto = (text: unknown): text is string =>
  typeof text === 'string' && text.length <= (BYTES / 3) * 4 && /^\/9j\/[A-Za-z0-9+/]+={0,2}$/.test(text)

export async function openPhoto(file: Blob) {
  if (file.size > FILE) throw new Error('large')
  return createImageBitmap(file)
}

/** Coordinates in the original image, independent of the preview size. */
export function frame(
  { width, height }: { width: number; height: number },
  zoom = 1,
  x = width / 2,
  y = height / 2,
) {
  const side = Math.min(width, height) / Math.max(1, zoom)
  const start = (center: number, length: number) =>
    Math.max(0, Math.min(length - side, center - side / 2))
  return { left: start(x, width), top: start(y, height), side }
}

export function drawPhoto(
  canvas: HTMLCanvasElement,
  image: ImageBitmap | HTMLCanvasElement,
  crop: ReturnType<typeof frame>,
) {
  const pen = canvas.getContext('2d')!
  pen.imageSmoothingQuality = 'high'
  pen.fillStyle = 'white'
  pen.fillRect(0, 0, canvas.width, canvas.height)
  pen.drawImage(image, crop.left, crop.top, crop.side, crop.side, 0, 0, canvas.width, canvas.height)
}

/** Only the confirmed square is encoded and sent to the room. */
export function shrink(image: ImageBitmap, crop: ReturnType<typeof frame>): string {
  let source: ImageBitmap | HTMLCanvasElement = image
  const square = (side: number, from: ImageBitmap | HTMLCanvasElement) => {
    const canvas = document.createElement('canvas')
    canvas.width = canvas.height = side
    drawPhoto(canvas, from, from === image ? crop : frame(from))
    return canvas
  }
  // By halves, so that a large picture doesn't end up with jagged edges.
  let side = Math.min(1024, Math.max(1, Math.round(crop.side)))
  while (side > SIDE * 2) {
    source = square(side, source)
    side = Math.round(side / 2)
  }
  const own = Math.max(1, Math.round(crop.side))
  for (const size of [SIDE, 256, 192, 128]) {
    const canvas = square(Math.min(size, own), source)
    for (let quality = 0.9; quality > 0.45; quality -= 0.06) {
      const text = canvas.toDataURL('image/jpeg', quality).split(',')[1]
      if (validPhoto(text)) return text
    }
  }
  throw new Error('large')
}
