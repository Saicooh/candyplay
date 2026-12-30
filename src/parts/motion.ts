import { tick } from 'svelte'
import { fade, slide } from 'svelte/transition'

const reduced = matchMedia('(prefers-reduced-motion: reduce)')
const easing = 'cubic-bezier(0.2, 0, 0, 1)'
// Animations started from code ignore the style rule for reduced motion, so check it here.
const lasting = (duration: number) => (reduced.matches ? 0 : duration)

/** Opens and closes the space of something that pushes the rest of the page. */
export function unfold(node: Element) {
  const { css, ...rest } = slide(node, { duration: lasting(180) })
  return { ...rest, css: (t: number, u: number) => `${css!(t, u)};opacity: ${t}` }
}

export const leave = (node: Element) => fade(node, { duration: lasting(120) })

/** Changes the order of a list and slides each row from where it was, with `moved` above the rest. */
export async function reorder(list: HTMLElement, moved: number, change: () => void) {
  const rows = ([...list.children] as HTMLElement[]).map((row) => ({ row, top: row.offsetTop }))
  change()
  await tick()
  for (const [i, { row, top }] of rows.entries()) {
    const by = top - row.offsetTop
    if (!by) continue
    const over = i === moved ? { zIndex: 1, background: 'var(--panel)' } : { zIndex: 0 }
    row.animate(
      [
        { ...over, transform: `translateY(${by}px)` },
        { ...over, transform: 'none' },
      ],
      { duration: lasting(180), easing },
    )
  }
}

/** Changes the height of a box that centers its content, keeping the content in view meanwhile. */
export async function resize(box: HTMLElement, content: HTMLElement, change: () => void) {
  const height = box.offsetHeight
  const top = content.offsetTop
  change()
  await tick()
  const by = box.offsetHeight - height
  if (!by) return
  const timing = { duration: lasting(180), easing }
  // The box keeps centering the content as it grows, so correct only the difference.
  const shift = top - content.offsetTop + by / 2
  // Its own height can depend on the box, so hold it at the final one.
  const final = { height: `${content.offsetHeight}px` }
  content.animate(
    [
      { ...final, transform: `translateY(${shift}px)` },
      { ...final, transform: 'none' },
    ],
    timing,
  )
  box.animate([{ height: `${height}px` }, { height: `${height + by}px` }], timing)
}
