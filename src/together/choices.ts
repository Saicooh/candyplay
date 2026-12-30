import { t } from '../lib/i18n'
import type { Control, Door } from '../lib/rooms'
import { colors } from '../state/room.svelte'

export const colorNames = () =>
  Object.fromEntries(
    Object.entries(colors).map(([color, name]) => [color, t(`settings.colors.${name}`)]),
  )
export const doors = (): [Door, string][] => [
  ['link', t('room.door.link')],
  ['ask', t('room.door.ask')],
  ['closed', t('room.door.closed')],
]
export const controls = (): [Control, string][] => [
  ['everyone', t('room.control.everyone')],
  ['host', t('room.control.host')],
]
