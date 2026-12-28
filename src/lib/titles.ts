import type { Media, Series } from './types.ts'

export function key(name: string) {
  return name
    .normalize('NFKD')
    .replace(/\p{M}/gu, '')
    .toLowerCase()
    .replaceAll('×', 'x')
    .replace(/[^a-z0-9\p{L}]/gu, '')
}

export function sortByName(list: Series[], locale: string) {
  const { compare } = new Intl.Collator(locale, { numeric: true })
  return list.sort((a, b) => compare(a.title, b.title))
}

export function indexTitles(all: Series[], aliases?: (m: Media) => string[]) {
  const byName = new Map<string, Series[]>()
  const names = all.map((s) => {
    const name = key(s.title)
    // Normalization can map distinct titles to the same key.
    const same = byName.get(name)
    if (same) same.push(s)
    else byName.set(name, [s])
    const other = s.current.sample?.aliases ?? aliases?.(s.current)
    // A NUL separator prevents matches from spanning two aliases.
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
