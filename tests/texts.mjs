// Pone los textos en español. Va antes que los módulos que los leen al cargarse.
import { readFileSync, readdirSync } from 'node:fs'
import { speak } from '../src/lib/i18n.ts'

const dir = new URL('../locales/', import.meta.url)
export const locales = Object.fromEntries(
  readdirSync(dir).map((f) => [f.slice(0, -5), JSON.parse(readFileSync(new URL(f, dir), 'utf8'))]),
)
speak('es', locales)
