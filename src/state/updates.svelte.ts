import { BundleType, getBundleType } from '@tauri-apps/api/app'
import { check, type Update } from '@tauri-apps/plugin-updater'
import { t } from '../lib/i18n'
import { checkDue, installUpdate, type Installation } from '../lib/update'
import { dialogs } from './dialogs.svelte'
import { library } from './library.svelte'
import { win } from './native'
import { notices } from './notices.svelte'
import { preferences } from './preferences.svelte'
import { router } from './router.svelte'

class Updates {
  installed = $state<boolean>()
  found = $state.raw<Update>()
  looking = $state(false)
  result = $state<'latest' | 'failed'>()
  dismissed = $state(false)
  installation = $state<Installation>({ stage: 'available' })
  #looked = 0
  #announced = false
  #installTurn = $state<number>()
  restarting = $derived(this.#installTurn === dialogs.turn)
  blocked = $derived(library.starting || !!notices.busy || preferences.saving)
  failed = $derived(
    this.installation.stage === 'downloadFailed' || this.installation.stage === 'installFailed',
  )
  status = $derived.by(() => {
    const { stage } = this.installation
    if (stage === 'downloading') return t('dialogs.update.downloading')
    if (stage === 'installing') return t('dialogs.update.installing')
    if (stage === 'downloadFailed') return t('updates.downloadFailed')
    if (stage === 'installFailed') return t('updates.notInstalled')
    return t(stage === 'ready' ? 'updates.ready' : 'updates.available', {
      version: this.found?.version ?? '',
    })
  })
  action = $derived(
    this.failed
      ? t('updates.retry')
      : this.installation.stage === 'ready'
        ? t('updates.restart')
        : t('updates.now'),
  )

  #bundle = getBundleType()
    .catch(() => {})
    .then((type) => (this.installed = type === BundleType.Nsis))

  async look() {
    if (this.looking || this.found) return
    this.looking = true
    this.result = undefined
    try {
      await this.#bundle
      if (!this.installed) return
      this.found = (await check({ timeout: 15000 })) ?? undefined
      if (!this.found) this.result = 'latest'
    } catch {
      this.result = 'failed'
    } finally {
      this.#looked = Date.now()
      this.looking = false
    }
  }

  /** Runs every minute while Candyplay is open, except during playback. */
  watch = async () => {
    if (
      preferences.saved.updates &&
      !this.looking &&
      !this.found &&
      checkDue(this.#looked, Date.now(), this.result === 'failed')
    )
      await this.look()
    this.#announce()
  }

  /** Waits for a moment when the notice can be seen. The sidebar button stays afterwards. */
  #announce() {
    if (!this.found || this.#announced) return
    if (this.installation.stage !== 'available' || this.dismissed) {
      this.#announced = true
      return
    }
    if (!document.hasFocus() || dialogs.element.open || notices.text || this.blocked) return
    this.#announced = true
    const banner =
      router.page === 'home' && !router.active && !router.identifying && !router.body?.scrollTop
    if (!banner) notices.show(this.status)
  }

  offer = () => {
    router.drawer = false
    if (preferences.dirty)
      router.ask(() => dialogs.show('update'), { view: 'settings', section: 'about' })
    else dialogs.show('update')
  }

  quick = () => {
    this.offer()
    void this.install()
  }

  install = async () => {
    if (!this.found || this.blocked || preferences.dirty) return
    if (this.installation.stage === 'downloading' || this.installation.stage === 'installing') return
    this.dismissed = false
    // Reopening the dialog to check progress doesn't renew permission to restart.
    this.#installTurn = dialogs.turn
    const visible = () => dialogs.element.open && dialogs.name === 'update'
    await installUpdate(
      this.found,
      this.installation,
      () => visible() && this.restarting && !this.blocked && !preferences.dirty,
      async () => (this.found = (await check({ timeout: 15000 })) ?? this.found!),
    )
    if (this.installation.stage === 'installFailed') await win?.show().catch(() => {})
    if (!visible() && (this.failed || this.installation.stage === 'ready')) notices.show(this.status)
  }
}
export const updates = new Updates()
