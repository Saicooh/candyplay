<script lang="ts">
  import { Download } from '@lucide/svelte'
  import { readReport, saveReport } from '../commands/report'
  import { t } from '../lib/i18n'
  import ResourceLink from '../settings/ResourceLink.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  const report = readReport()
  async function save() {
    // Keep the report open if the user cancels.
    if (await report.then(saveReport, () => false)) dialogs.close()
  }
</script>

<p>{t('dialogs.report.text')}</p>
{#await report}
  <pre aria-busy="true"></pre>
{:then text}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <pre tabindex="0" role="region" aria-label={t('dialogs.report.title')}>{text}</pre>
{:catch error}
  <p role="alert">{String(error)}</p>
{/await}
<div class="actions end">
  <span class="first"><ResourceLink target="issues" title={t('dialogs.report.issue')} /></span>
  <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
  <button class="btn primary" onclick={save}>
    <Download />{t('dialogs.report.save')}
  </button>
</div>

<style>
  pre {
    height: min(24rem, 42vh);
    margin: 0;
    padding: 1rem 1.15rem;
    overflow: auto;
    scrollbar-width: thin;
    border: 1px solid var(--line);
    border-radius: 0.7rem;
    background: var(--control);
    font:
      0.88rem/1.55 Consolas,
      monospace;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
  }
</style>
