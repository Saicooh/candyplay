import { invoke } from '@tauri-apps/api/core'
import { native } from '../state/native'

export async function notifyEpisode(title: string, body: string) {
  if (!native) return false
  return invoke<boolean>('notify_episode', { title, body }).catch(() => false)
}
