/** The version whose highlights are shown. Change it together with the list below. */
export const edition = '0.8.0'
export const highlights = ['lists', 'roulette', 'sync', 'copies'] as const
export type Highlight = (typeof highlights)[number]

/** New installations start with the tutorial, so nothing is news to them. */
export const unread = (seen: string | null, firstVisit: boolean) => !firstVisit && seen !== edition
