import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { edition, unread } from '../src/lib/news.ts'

test('Las novedades se muestran una vez al actualizar y nunca en una instalación nueva', () => {
  assert.equal(unread(null, false), true)
  assert.equal(unread('0.7.0', false), true)
  assert.equal(unread(edition, false), false)
  assert.equal(unread(null, true), false)
})

test('Las novedades corresponden a una versión del registro de cambios', () => {
  const versions = [...readFileSync('CHANGELOG.md', 'utf8').matchAll(/^## (\S+)/gm)].map((m) => m[1])
  assert.ok(versions.includes(edition))
})
