import { locale, speak, type Texts } from './lib/i18n'

// Para añadir un idioma basta con dejar su archivo en locales
const files = import.meta.glob<Texts>('../locales/*.json', { eager: true, import: 'default' })
const all = Object.fromEntries(
  Object.entries(files).map(([path, texts]) => [path.match(/([\w-]+)\.json$/)![1], texts]),
)
/** Los idiomas que hay, con el nombre que se dan a sí mismos. */
export const languages = Object.entries(all).map(
  ([id, texts]) => [id, texts.language as string] as const,
)

/** El elegido en Ajustes o el de Windows. Sin traducción, inglés. */
function chosen() {
  const system = navigator.languages.map((l) => l.split('-')[0])
  try {
    system.unshift(JSON.parse(localStorage.getItem('prefs') ?? '{}').language)
  } catch {
    // Unos ajustes ilegibles tampoco impiden abrir Candyplay
  }
  return system.find((l) => l in all) ?? 'en'
}
// Los textos se leen al cargar cada módulo, así que este va primero y para cambiar de idioma se recarga la ventana
speak(chosen(), all, navigator.languages)
document.documentElement.lang = locale
