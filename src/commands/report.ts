import { invoke } from '@tauri-apps/api/core'
import { version } from '../../package.json'
import { t } from '../lib/i18n'
import type { Screen } from '../lib/picture'
import { reportText, type Report } from '../lib/report'
import { notices } from '../state/notices.svelte'
import { preferences } from '../state/preferences.svelte'

export async function readReport() {
  const [report, screen] = await Promise.all([
    invoke<Report>('report'),
    invoke<Screen>('screen').catch(() => undefined),
  ])
  return reportText(report, { version, settings: preferences.saved, screen })
}
export async function saveReport(text: string) {
  try {
    const saved = await invoke<boolean>('save_report', { text })
    if (saved) notices.show(t('notices.reportSaved'))
    return saved
  } catch (e) {
    notices.fail(e)
    return false
  }
}
