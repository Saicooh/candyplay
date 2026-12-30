/** Everything that can be sent. Each one has a drawing in `assets/emoji` and in the player's `emoji.lua`. */
export const reactions = [
  'heart',
  'laugh',
  'wow',
  'cry',
  'fire',
  'clap',
  'like',
  'dislike',
  'hearteyes',
  'love',
  'rofl',
  'tear',
  'plead',
  'angry',
  'scream',
  'mindblown',
  'think',
  'eyes',
  'skull',
  'cool',
  'sleepy',
  'nervous',
  'smirk',
  'clown',
  'salute',
  'party',
  'partying',
  'hundred',
  'broken',
  'popcorn',
] as const
export type Reaction = (typeof reactions)[number]
/** One for each key from 1 to 6. */
export const usual: Reaction[] = reactions.slice(0, 6)

const known = (kind: unknown): kind is Reaction => reactions.includes(kind as Reaction)
export const readReactions = (saved: unknown): Reaction[] =>
  Array.isArray(saved) &&
  saved.length === usual.length &&
  new Set(saved).size === saved.length &&
  saved.every(known)
    ? saved
    : [...usual]
/** Puts one in a place. If it already had another, they swap. */
export function place(chosen: Reaction[], at: number, kind: Reaction) {
  const before = chosen.indexOf(kind)
  return chosen.map((k, i) => (i === at ? kind : i === before ? chosen[at] : k))
}
