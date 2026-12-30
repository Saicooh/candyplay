import { test } from 'node:test'
import assert from 'node:assert/strict'
import { frame, drawPhoto, shrink, validPhoto, openPhoto } from '../src/lib/photo.ts'

test('El encuadre empieza centrado y permite llegar a los extremos sin dejar huecos', () => {
  const wide = { width: 1200, height: 600 }
  assert.deepEqual(frame(wide), { left: 300, top: 0, side: 600 })
  assert.deepEqual(frame(wide, 2, 100, 1000), { left: 0, top: 300, side: 300 })
  assert.deepEqual(frame({ width: 600, height: 1200 }, 3, 800, 100), { left: 400, top: 0, side: 200 })
  assert.deepEqual(frame(wide, 1, 1000, 0), { left: 600, top: 0, side: 600 })
})

test('La miniatura se genera con el mismo recorte que la vista previa incluso al reducir por etapas', (t) => {
  const image = { width: 4000, height: 3000 }
  const crop = frame(image, 2, 3100, 1400)
  const calls = []
  const canvas = () => ({
    getContext: () => ({
      fillRect() {},
      drawImage(...args) {
        calls.push(args)
      },
    }),
    toDataURL: () => 'data:image/jpeg;base64,/9j/AAAA',
  })
  globalThis.document = { createElement: canvas }
  t.after(() => {
    delete globalThis.document
  })
  drawPhoto({ ...canvas(), width: 640, height: 640 }, image, crop)
  assert(validPhoto(shrink(image, crop)))
  assert.deepEqual(calls[0].slice(0, 5), [image, 2350, 650, 1500, 1500])
  assert.deepEqual(calls[1].slice(0, 5), calls[0].slice(0, 5))
  assert.deepEqual(calls.at(-1).slice(1), [0, 0, 1024, 1024, 0, 0, 320, 320])
})

test('Las fotos demasiado grandes se rechazan antes de decodificar', async () => {
  await assert.rejects(openPhoto({ size: 30_000_001 }), /large/)
})
