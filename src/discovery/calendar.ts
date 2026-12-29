import { dayAt } from './anime.ts'

export type Level = 'day' | 'month' | 'year'

// AniList's time filters use signed 32-bit Unix seconds.
const firstDay = dayAt(-2147483648 * 1000, 1)
const lastDay = dayAt(2147483647 * 1000, -1)
export function clampDay(time: number) {
  return Math.max(firstDay, Math.min(lastDay, time))
}

export function monday(time: number) {
  return dayAt(time, -((new Date(time).getDay() + 6) % 7))
}

export function shiftMonth(time: number, offset: number) {
  const d = new Date(time)
  const y = d.getFullYear()
  const m = d.getMonth() + offset
  const last = new Date(y, m + 1, 0).getDate()
  return new Date(y, m, Math.min(d.getDate(), last)).getTime()
}

export function gridFor(time: number, level: Level) {
  const d = new Date(time)
  const y = d.getFullYear()
  if (level === 'year') {
    const first = y - (y % 10) - 1
    return Array.from({ length: 12 }, (_, i) => new Date(first + i, 0, 1).getTime())
  }
  if (level === 'month') return Array.from({ length: 12 }, (_, i) => new Date(y, i, 1).getTime())
  const first = monday(new Date(y, d.getMonth(), 1).getTime())
  return Array.from({ length: 42 }, (_, i) => dayAt(first, i))
}

export function samePeriod(a: number, b: number, level: Level) {
  if (level === 'day') return a === b
  const left = new Date(a)
  const right = new Date(b)
  return (
    left.getFullYear() === right.getFullYear() &&
    (level === 'year' || left.getMonth() === right.getMonth())
  )
}
