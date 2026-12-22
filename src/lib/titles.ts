export function key(name: string) {
  return name
    .normalize('NFKD')
    .replace(/\p{M}/gu, '')
    .toLowerCase()
    .replace(/[^a-z0-9\p{L}]/gu, '')
    .replaceAll('×', '')
}
/** Series con portada incluida en la aplicación. */
export const names = [
  'Frieren',
  'Jujutsu Kaisen',
  'SPY×FAMILY',
  'Demon Slayer',
  'Bocchi the Rock!',
  'DAN DA DAN',
  'One Piece',
  'Chainsaw Man',
  'Los diarios de la boticaria',
  'Attack on Titan',
  'Solo Leveling',
  'Death Note',
]
const art = ['art3', 'm1', 'm2', 'm8', 'm4', 'm3', 'm10', 'm6', 'm7', 'm9', 'm5', 'm14']
const aliases = [
  ['sousounofrieren', 'frierenbeyondjourneysend', 'frierenmasalladelfinaldelviaje'],
  [],
  ['spyxfamily'],
  ['kimetsunoyaiba', 'demonslayerkimetsunoyaiba'],
  [],
  [],
  [],
  [],
  ['kusuriyanohitorigoto', 'theapothecarydiaries'],
  ['shingekinokyojin'],
  ['oredakelevelupnaken'],
  [],
]
const known = (slug: string) => names.findIndex((n, i) => key(n) === slug || aliases[i].includes(slug))
export function artKey(title: string) {
  return art[known(key(title))]
}
export function matches(title: string, q: string) {
  const slug = key(title)
  return slug.includes(q) || (aliases[known(slug)] ?? []).some((a) => a.includes(q))
}
