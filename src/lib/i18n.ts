import type base from '../../locales/es.json'

export type Texts = { [key: string]: string | Texts }
type Paths<T> = {
  [K in keyof T & string]: T[K] extends string | { other: string } ? K : `${K}.${Paths<T[K]>}`
}[keyof T & string]
export type Key = Paths<typeof base>

let texts: Texts = {}
let rules = new Intl.PluralRules('es')
export let locale = 'es'

/** Replace plural groups as a unit because languages use different plural categories. */
function merge(under: Texts, over: Texts): Texts {
  const all = { ...under }
  for (const [key, value] of Object.entries(over)) {
    const old = all[key]
    all[key] =
      typeof value === 'object' && typeof old === 'object' && !('other' in value)
        ? merge(old, value)
        : value
  }
  return all
}

export function speak(language: string, all: Record<string, Texts>, preferred: readonly string[] = []) {
  texts = [all.es, all.en, all[language]].reduce<Texts>((under, over) => merge(under, over ?? {}), {})
  locale = preferred.find((l) => l.split('-')[0] === language) ?? language
  rules = new Intl.PluralRules(language)
}

export const section = (name: string) => texts[name] as Texts

/** For plural keys, `n` selects the form. */
export function t(key: Key, values: Record<string, string | number> = {}): string {
  let found: string | Texts | undefined = texts
  for (const part of key.split('.')) found = typeof found === 'object' ? found[part] : undefined
  if (typeof found === 'object') found = found[rules.select(Number(values.n))] ?? found.other
  if (typeof found !== 'string') return key
  return found.replace(/\{(\w+)\}/g, (all, name) => String(values[name] ?? all))
}

export const decimal = (value: number, digits?: number) =>
  (digits === undefined ? String(value) : value.toFixed(digits)).replace('.', t('player.decimal'))
