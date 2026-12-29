import assert from 'node:assert/strict'
import { test } from 'node:test'
import { fadeImage } from '../src/parts/fadeImage.ts'

function cover() {
  const pending = Promise.withResolvers()
  const image = Object.assign(new EventTarget(), {
    dataset: {},
    complete: false,
    naturalWidth: 0,
    getAttribute: () => 'cover.jpg',
    decode: () => pending.promise,
  })
  return { image, pending }
}

test('La portada espera a que termine la decodificación antes de aparecer', async () => {
  const { image, pending } = cover()
  const detach = fadeImage('cover.jpg')(image)
  assert.equal(image.dataset.picture, 'loading')
  image.complete = true
  image.naturalWidth = 400
  image.dispatchEvent(new Event('load'))
  assert.equal(image.dataset.picture, 'loading')
  pending.resolve()
  await pending.promise
  assert.equal(image.dataset.picture, 'ready')
  detach()
})

test('Se descarta la portada anterior al cambiar de día y se detiene la carga tras un error', async () => {
  const { image, pending } = cover()
  image.complete = true
  image.naturalWidth = 400
  const detach = fadeImage('cover.jpg')(image)
  detach()
  const reset = fadeImage('different.jpg')(image)
  pending.resolve()
  await pending.promise
  assert.equal(image.dataset.picture, 'loading')
  image.dispatchEvent(new Event('error'))
  assert.equal(image.dataset.picture, 'failed')
  reset()
})

test('La portada en caché se muestra sin esperar otro evento de carga', async () => {
  const { image, pending } = cover()
  image.complete = true
  image.naturalWidth = 400
  const detach = fadeImage('cover.jpg')(image)
  pending.resolve()
  await pending.promise
  assert.equal(image.dataset.picture, 'ready')
  detach()
})
