import { locale, speak, type Texts } from './lib/i18n'

const files = import.meta.glob<Texts>('../locales/*.json', { eager: true, import: 'default' })
const all = Object.fromEntries(
  Object.entries(files).map(([path, texts]) => [path.match(/([\w-]+)\.json$/)![1], texts]),
)
export const languages = Object.entries(all).map(
  ([id, texts]) => [id, texts.language as string] as const,
)

function chosen() {
  const system = navigator.languages.map((l) => l.split('-')[0])
  try {
    system.unshift(JSON.parse(localStorage.getItem('prefs') ?? '{}').language)
  } catch {
    // Fall back to the browser's language list if saved preferences are unreadable.
  }
  return system.find((l) => l in all) ?? 'en'
}
// Other modules translate labels at import time, so switching languages requires a reload.
speak(chosen(), all, navigator.languages)
document.documentElement.lang = locale
