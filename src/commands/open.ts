import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { tick } from 'svelte'
import { t } from '../lib/i18n'
import { edition, unread } from '../lib/news'
import type { Snapshot } from '../lib/types'
import { dialogs } from '../state/dialogs.svelte'
import { library } from '../state/library.svelte'
import { lists, trackers, type Provider } from '../state/tracking.svelte'
import { native, shareTexts } from '../state/native'
import { notices } from '../state/notices.svelte'
import { queue } from '../state/queue.svelte'
import { preferences } from '../state/preferences.svelte'
import { router } from '../state/router.svelte'
import { updates } from '../state/updates.svelte'
import { needsApp } from './episodes'
import { play } from './playback.svelte'
import { connectRoom, openedWith } from './room.svelte'

// App stores preferences on mount, including on the first launch.
const firstVisit = localStorage.getItem('prefs') === null

function welcome() {
  const news = unread(localStorage.getItem('news'), firstVisit)
  if (router.page !== 'home' || dialogs.element.open || notices.busy) return
  if (news) {
    localStorage.setItem('news', edition)
    void dialogs.show('news')
  } else if (firstVisit && !library.db.items.length && !library.db.folders.length) {
    void dialogs.show('guide')
  }
}

async function land(data: Snapshot) {
  await tick()
  if (preferences.dirty) return router.ask(() => land(data), { view: 'home', play: data.opened })
  router.go('home')
  const m = data.items.find((i) => i.id === data.opened)
  if (m) await play(m)
}
export async function open(label: string, command: string, args: Record<string, unknown> = {}) {
  const data = await library.run(label, command, args)
  if (data) await land(data)
}
export function chooseFile() {
  if (preferences.dirty) return router.ask(chooseFile)
  dialogs.close()
  if (!needsApp()) open(t('notices.openingFile'), 'choose')
}
export function toggleExample() {
  if (preferences.dirty) return router.ask(toggleExample)
  library.toggleSample()
  queue.clear()
  router.go('home')
}

export function start() {
  if (firstVisit) localStorage.setItem('news', edition)
  // Skip startup imports after a language change to avoid reopening the launch files.
  const later = preferences.reloaded()
  const resume = () => router.go(later?.view ?? 'settings', later?.section)
  if (later) resume()
  const disconnect = connectRoom()
  if (!native) return welcome()
  library.starting = true
  if (preferences.saved.updates) updates.look()
  const receive = (data: Snapshot) => {
    notices.busy = ''
    library.receive(data)
    library.scans++
    return land(data)
  }
  const events = [
    listen('scanning', () => (notices.busy = t('notices.findingVideos'))),
    listen<Snapshot>('imported', (e) => {
      dialogs.close()
      receive(e.payload)
    }),
    listen<string>('failed', (e) => notices.fail(e.payload)),
    listen<Provider>('tracking-pending', ({ payload }) => trackers[payload].sync()),
    listen<[Provider, string]>('tracking-error', ({ payload: [provider, issue] }) => {
      trackers[provider].issue = issue
    }),
  ]
  shareTexts()
    .then(async () => {
      const invited = await openedWith()
      for (const list of lists) void list.run('status')
      if (!later) {
        const data = await invoke<Snapshot>('startup')
        await receive(data)
        // Someone who opened a video or an invitation did not come for the news. Leave it for the next start.
        if (!data.opened && !invited) welcome()
        return
      }
      await library.reload()
      if (later.view) resume()
      const m = library.find(later.play ?? 0)
      if (m) await play(m)
    })
    .catch(notices.fail)
    .finally(() => {
      library.starting = false
    })
  const retry = () => {
    if (preferences.saved.updates && updates.result === 'failed') void updates.look()
    for (const list of lists) if (list.pending.length) list.sync()
  }
  window.addEventListener('online', retry)
  return () => {
    window.removeEventListener('online', retry)
    disconnect()
    events.forEach((f) => f.then((remove) => remove()))
  }
}
