import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { edition, pendingNews, releaseNotes, releases } from '../src/lib/news.ts'
import { locales } from './texts.mjs'

const changelog = readFileSync('CHANGELOG.md', 'utf8')
const versions = [...changelog.matchAll(/^## (\S+)/gm)].map((m) => m[1])

test('El aviso automático no aparece en una instalación nueva ni se repite al reiniciar', () => {
  assert.deepEqual(pendingNews(null, true), [])
  assert.deepEqual(pendingNews(edition, false), [])
})

test('Al actualizar se reúnen solo las versiones posteriores a la última vista, de más nueva a más antigua', () => {
  for (const [i, { version }] of releases.entries()) {
    if (!i) continue
    assert.deepEqual(pendingNews(version, false), releases.slice(0, i))
  }
})

test('Una instalación anterior a la 0.8.0 recibe todas las novedades disponibles', () => {
  for (const seen of [null, '0.7.0']) {
    assert.deepEqual(pendingNews(seen, false), releases)
  }
})

test('Los parches intermedios respetan el orden numérico y retroceder de versión no anuncia cambios', () => {
  assert.deepEqual(pendingNews('0.8.12', false), pendingNews('0.8.0', false))
  assert.deepEqual(pendingNews('0.9.1', false), pendingNews('0.9.0', false))
  assert.deepEqual(pendingNews('99.0.0', false), [])
  assert.deepEqual(pendingNews('invalid', false), [releases[0]])
})

test('Cada novedad tiene título, resumen y acceso en todos los idiomas', () => {
  const highlights = releases.flatMap((release) => release.highlights)
  assert.equal(new Set(highlights).size, highlights.length)
  for (const { news } of Object.values(locales)) {
    for (const name of highlights) {
      for (const key of ['title', 'text', 'open']) assert.ok(news[name]?.[key]?.trim(), `${name}.${key}`)
    }
  }
})

test('Se conservan las novedades desde la 0.8.0 hasta la versión de Candyplay', () => {
  assert.equal(edition, JSON.parse(readFileSync('package.json', 'utf8')).version)
  assert.deepEqual(
    releases.map((release) => release.version),
    versions.slice(0, versions.indexOf('0.8.0') + 1),
  )
})

test('El historial incluye todas las notas en el idioma elegido, incluso antes de la 0.8.0', () => {
  const es = releaseNotes(changelog, 'es-CL')
  const en = releaseNotes(changelog, 'en-US')
  for (const archive of [es, en]) {
    assert.deepEqual(
      archive.map((entry) => entry.version),
      versions,
    )
    assert.ok(archive.every((entry) => entry.changes.length > 0))
  }
  assert.match(es.find((entry) => entry.version === '0.3.0').changes[0], /MyAnimeList y AniList/)
  assert.match(en.find((entry) => entry.version === '0.3.0').changes[0], /MyAnimeList and AniList/)
  const all = [...changelog.matchAll(/^- (.+)$/gm)].map((m) => m[1])
  assert.deepEqual([...es, ...en].flatMap((entry) => entry.changes).sort(), all.sort())
})
