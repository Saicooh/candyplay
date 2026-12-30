/** The version whose highlights are shown. Change it together with the list below. */
export const edition = '0.10.0'
export const highlights = ['episodes', 'alerts', 'merge', 'syncHistory', 'parts'] as const
export type Highlight = (typeof highlights)[number]

/** New installations start with the tutorial, so nothing is news to them. */
export const unread = (seen: string | null, firstVisit: boolean) => !firstVisit && seen !== edition
