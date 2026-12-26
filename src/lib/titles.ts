import type { Media, Series } from './types.ts'

export function key(name: string) {
  return name
    .normalize('NFKD')
    .replace(/\p{M}/gu, '')
    .toLowerCase()
    .replaceAll('×', 'x')
    .replace(/[^a-z0-9\p{L}]/gu, '')
}

/** Ordena la lista filtrada usando un único comparador para todos sus títulos. */
export function sortByName(list: Series[], locale: string) {
  const { compare } = new Intl.Collator(locale, { numeric: true })
  return list.sort((a, b) => compare(a.title, b.title))
}

/** Se reconstruye al cambiar las series o sus alias, no al escribir cada letra. */
export function indexTitles(all: Series[], aliases?: (m: Media) => string[]) {
  const byName = new Map<string, Series[]>()
  const names = all.map((s) => {
    const name = key(s.title)
    // Dos títulos distintos pueden coincidir tras quitar acentos o signos.
    const same = byName.get(name)
    if (same) same.push(s)
    else byName.set(name, [s])
    const other = s.current.sample?.aliases ?? aliases?.(s.current)
    // El separador nunca aparece en una clave. Una coincidencia no puede cruzar dos nombres.
    return other?.length ? [name, ...other.map(key)].join('\0') : name
  })
  function exact(q: string, except?: string) {
    return byName.get(q)?.find((s) => s.title !== except)
  }
  function mergeTarget(title: string, except: string) {
    const q = key(title)
    return q ? exact(q, except) : undefined
  }
  function matching(q: string, limit = Infinity) {
    const found: Series[] = []
    for (let i = 0; i < names.length && found.length < limit; i++) {
      if (names[i].includes(q)) found.push(all[i])
    }
    return found
  }
  return { exact, matching, mergeTarget }
}
