import assert from 'node:assert/strict'
import { test } from 'node:test'
import sharp from 'sharp'

test('El tutorial incluye las tres animaciones y alternativas estáticas en ambos idiomas', async () => {
  for (const language of ['es', 'en']) {
    for (const step of ['folder', 'resume', 'explore']) {
      const path = 'public/guide/' + step + '-' + language
      const clip = await sharp(path + '.webp').metadata()
      const still = await sharp(path + '-still.webp').metadata()
      assert.ok(clip.pages > 1, path)
      assert.equal(clip.loop, 0)
      assert.equal(clip.width, 1800)
      assert.equal(clip.height, 728)
      if (step === 'resume') {
        assert.ok(clip.hasAlpha, path)
        assert.ok(still.hasAlpha, path)
      }
      assert.equal(still.pages ?? 1, 1)
      assert.equal(clip.width, still.width)
      assert.equal(clip.height, still.height)
    }
  }
})
