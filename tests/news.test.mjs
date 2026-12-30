import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { edition, highlights, unread } from '../src/lib/news.ts'
import { locales } from './texts.mjs'

test('Las novedades se muestran una vez al actualizar y nunca en una instalación nueva', () => {
  assert.equal(unread(null, false), true)
  assert.equal(unread('0.8.0', false), true)
  assert.equal(unread('0.9.0', false), true)
  assert.equal(unread(edition, false), false)
  assert.equal(unread(null, true), false)
})

test('Cada novedad tiene título, resumen y acceso en todos los idiomas', () => {
  for (const { news } of Object.values(locales)) {
    for (const name of highlights) {
      for (const key of ['title', 'text', 'open']) assert.ok(news[name]?.[key]?.trim(), `${name}.${key}`)
    }
  }
})

test('Las novedades corresponden a una versión del registro de cambios', () => {
  const versions = [...readFileSync('CHANGELOG.md', 'utf8').matchAll(/^## (\S+)/gm)].map((m) => m[1])
  assert.ok(versions.includes(edition))
})
