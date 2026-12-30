import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { edition, pendingNews, releaseNotes, releases } from '../src/lib/news.ts'
import { locales } from './texts.mjs'

const changelog = readFileSync('CHANGELOG.md', 'utf8')
const versions = [...changelog.matchAll(/^## (\S+)/gm)].map((m) => m[1])
const es = releaseNotes(changelog, 'es-CL')
const en = releaseNotes(changelog, 'en-US')
const grouped = versions.indexOf('1.0.2') + 1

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
  for (const archive of [es, en]) {
    assert.deepEqual(
      archive.map((entry) => entry.version),
      versions,
    )
    assert.ok(archive.every((entry) => entry.sections.length > 0))
    assert.ok(archive.flatMap((entry) => entry.sections).every((section) => section.changes.length > 0))
    for (const { summary, sections } of archive.slice(grouped)) {
      assert.equal(summary, '')
      assert.equal(sections.length, 1)
      assert.equal(sections[0].title, '')
    }
  }
  assert.match(
    es.find((entry) => entry.version === '0.3.0').sections[0].changes[0],
    /MyAnimeList y AniList/,
  )
  assert.match(
    en.find((entry) => entry.version === '0.3.0').sections[0].changes[0],
    /MyAnimeList and AniList/,
  )
  const all = [...changelog.matchAll(/^- (.+)$/gm)].map((m) => m[1])
  const sections = [...es, ...en].flatMap((entry) => entry.sections)
  assert.deepEqual(sections.flatMap((section) => section.changes).sort(), all.sort())
})

test('Desde la 1.0.2 las notas tienen resumen y categorías equivalentes en ambos idiomas', () => {
  const categories = new Map([
    ['✨ Novedades', '✨ New features'],
    ['🎨 Mejoras', '🎨 Improvements'],
    ['🐛 Correcciones', '🐛 Fixes'],
    ['🔒 Privacidad y compatibilidad', '🔒 Privacy and compatibility'],
  ])
  assert.ok(grouped > 0)
  for (const [i, entry] of es.slice(0, grouped).entries()) {
    for (const notes of [entry, en[i]]) {
      assert.ok(notes.summary && !notes.summary.includes('\n'), notes.version)
      assert.doesNotMatch(notes.summary, /setup\.exe/)
      for (const { changes } of notes.sections) {
        for (const change of changes) assert.match(change, /^\*\*[^*]+\.\*\* .+/)
      }
    }
    const titles = entry.sections.map((s) => s.title)
    assert.deepEqual(
      titles,
      [...categories.keys()].filter((title) => titles.includes(title)),
    )
    assert.deepEqual(
      en[i].sections.map((s) => s.title),
      titles.map((title) => categories.get(title)),
    )
    assert.deepEqual(
      en[i].sections.map((s) => s.changes.length),
      entry.sections.map((s) => s.changes.length),
    )
  }
})

test('El instalador cierra cada idioma y la comparación enlaza la versión anterior', () => {
  const blocks = changelog.split(/^## /m).slice(1, grouped + 1)
  for (const [i, release] of blocks.entries()) {
    const [header, english, spanish] = release.trim().split(/^### /m)
    assert.match(header.trim(), /^\d+\.\d+\.\d+ — \d{4}-\d{2}-\d{2}$/)
    assert.ok(english.startsWith('English') && spanish.startsWith('Español'))
    const [text, link] = spanish.split(/^\[All changes \/ Todos los cambios\]/m)
    for (const block of [english, text]) {
      assert.ok(block.trim().split('\n').at(-1).includes(`Candyplay_${versions[i]}_x64-setup.exe`))
    }
    assert.ok(link.endsWith(`/compare/v${versions[i + 1]}...v${versions[i]})`))
  }
})
