import { BundleType, getBundleType } from '@tauri-apps/api/app'
import { check, type Update } from '@tauri-apps/plugin-updater'
import { t } from '../lib/i18n'
import { dialogs } from './dialogs.svelte'
import { native, win } from './native'
import { notices } from './notices.svelte'
import { preferences } from './preferences.svelte'
import { router } from './router.svelte'

/** Busca e instala versiones nuevas. Solo se actualizan las copias que puso el instalador. */
class Updates {
  installed = $state(false)
  found = $state.raw<Update>()
  looking = $state(false)
  /** Qué pasó la última vez que se buscó a mano. */
  result = $state<'latest' | 'failed'>()
  /** Parte descargada, de 0 a 1, o nada si no se está actualizando. */
  progress = $state<number>()
  #downloaded = false
  constructor() {
    if (native) getBundleType().then((type) => (this.installed = type === BundleType.Nsis))
  }
  /** Al abrir Candyplay no se dice nada si falla. */
  async look(asked = false) {
    if (this.looking || this.found || !native) return
    if ((await getBundleType()) !== BundleType.Nsis) return
    this.looking = true
    this.result = undefined
    try {
      this.found = (await check({ timeout: 15000 })) ?? undefined
      if (asked && !this.found) this.result = 'latest'
    } catch {
      if (asked) this.result = 'failed'
    } finally {
      this.looking = false
    }
  }
  offer = () => {
    router.drawer = false
    // Al instalarla se cierra Candyplay y se perderían los ajustes sin guardar
    if (preferences.dirty) router.ask(() => dialogs.show('update'))
    else dialogs.show('update')
  }
  install = async () => {
    const update = this.found
    if (!update || this.progress !== undefined) return
    let size = 0
    let done = 0
    this.progress = 0
    try {
      if (!this.#downloaded) {
        await update.download((e) => {
          if (e.event === 'Started') size = e.data.contentLength ?? 0
          else if (e.event === 'Progress') done += e.data.chunkLength
          if (size) this.progress = Math.min(1, done / size)
        })
        this.#downloaded = true
      }
      // Cerrar el diálogo aplaza la instalación. La descarga queda hecha para la próxima vez.
      if (dialogs.element.open && dialogs.name === 'update') await update.install()
    } catch {
      if (this.#downloaded) {
        // Antes de abrir el instalador se oculta la ventana y se olvida la descarga
        this.found = undefined
        this.#downloaded = false
        await win?.show()
      }
      dialogs.close()
      notices.show(t('updates.notInstalled'))
    } finally {
      this.progress = undefined
    }
  }
}
export const updates = new Updates()
