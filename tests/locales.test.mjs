import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync, readdirSync } from 'node:fs'
import { locales } from './texts.mjs'
import { speak, t } from '../src/lib/i18n.ts'

/** Cada texto por su clave completa. Las formas de un plural cuentan como uno solo. */
function flat(texts, at = '') {
  return Object.entries(texts).flatMap(([key, value]) =>
    typeof value === 'string' || 'other' in value ? [[at + key, value]] : flat(value, at + key + '.'),
  )
}
const forms = (text) => (typeof text === 'string' ? [text] : Object.values(text))
const holes = (text) => [...new Set(text.match(/\{\w+\}/g) ?? [])].sort().join(' ')

for (const [language, texts] of Object.entries(locales)) {
  const base = new Map(flat(locales.es))
  test(`${language} tiene los mismos textos que el español`, () => {
    const own = new Map(flat(texts))
    assert.deepEqual([...own.keys()].sort(), [...base.keys()].sort())
    for (const [key, text] of own) {
      const values = holes(base.get(key).other ?? base.get(key))
      // El singular puede escribir el número con letra
      assert.equal(holes(text.other ?? text), values, key)
      for (const form of forms(text)) {
        assert.ok(form.trim(), key)
        assert.ok(
          holes(form)
            .split(' ')
            .every((hole) => values.includes(hole)),
          key,
        )
      }
    }
  })
}
test('las claves que se piden existen y no sobra ninguna', () => {
  const known = new Set(flat(locales.es).map(([key]) => key))
  const read = (dir, kind) =>
    readdirSync(new URL(dir, import.meta.url), { recursive: true })
      .filter((f) => kind.test(f))
      .map((f) => [f, readFileSync(new URL(dir + f.replaceAll('\\', '/'), import.meta.url), 'utf8')])
  const sources = [
    ...read('../src/', /\.(svelte|ts)$/).map(([f, text]) => [f, text, '']),
    ...read('../src-tauri/src/player/lua/', /\.lua$/).map(([f, text]) => [f, text, 'player.']),
    ...read('../src-tauri/src/', /\.rs$/).map(([f, text]) => [
      f,
      text.split('#[cfg(test)]')[0],
      'native.',
    ]),
  ]
  const used = new Set(['language'])
  for (const [file, text, group] of sources) {
    for (const [, key] of text.matchAll(/\bt(?:_with)?\(\s*['"]([\w.]+)['"]/g)) {
      assert.ok(known.has(group + key), `${file} pide ${group + key}`)
    }
    // Las claves también se eligen con condiciones o se completan con un identificador
    for (const [, key] of text.matchAll(/['"`]([\w.]+(?:\$\{[^}`]+\}[\w.]*)*)['"`]/g)) {
      const pattern = new RegExp(
        `^${(group + key).replaceAll('.', '\\.').replace(/\$\{[^}]+\}/g, '[\\w.]+')}$`,
      )
      if (key.includes('.') || group) for (const k of known) if (pattern.test(k)) used.add(k)
    }
    for (const [, key] of text.matchAll(/['"]([\w.]+\.)['"]\s*(?:\.\.|\+)/g)) {
      for (const k of known) if (k.startsWith(group + key)) used.add(k)
    }
  }
  assert.deepEqual(
    [...known].filter((k) => !used.has(k)),
    [],
  )
})
test('elige la forma del plural y completa lo que falta en inglés', () => {
  const some = {
    es: { a: { one: '{n} vídeo', other: '{n} vídeos' }, b: 'Hola' },
    en: { b: 'Hello' },
    fr: {},
  }
  speak('es', some)
  assert.deepEqual([t('a', { n: 1 }), t('a', { n: 2 }), t('nada')], ['1 vídeo', '2 vídeos', 'nada'])
  speak('fr', some)
  assert.deepEqual([t('a', { n: 5 }), t('b')], ['5 vídeos', 'Hello'])
  speak('es', locales)
})
