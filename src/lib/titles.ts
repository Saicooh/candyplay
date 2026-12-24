export function key(name: string) {
  return name
    .normalize('NFKD')
    .replace(/\p{M}/gu, '')
    .toLowerCase()
    .replaceAll('×', 'x')
    .replace(/[^a-z0-9\p{L}]/gu, '')
}
export function matches(title: string, q: string, aliases: string[] = []) {
  return key(title).includes(q) || aliases.some((alias) => key(alias).includes(q))
}
