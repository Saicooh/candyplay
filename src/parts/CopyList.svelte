<script lang="ts">
  import { Upload } from '@lucide/svelte'
  import { dayName, hour } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { AutoCopy } from '../lib/types'
  let {
    copies,
    disabled = false,
    onpick,
  }: { copies: AutoCopy[]; disabled?: boolean; onpick: (copy: AutoCopy) => void } = $props()
  const date = (copy: AutoCopy) => `${dayName(copy.created)}, ${hour(copy.created)}`
</script>

<ul class="list">
  {#each copies as copy (copy.name)}
    <li>
      <div class="grow">
        <h3>{date(copy)}</h3>
        <p>
          {t('copies.episodes', { n: copy.episodes })}, {t('copies.watched', { n: copy.watched })}
          {#if copy.update}<br />{t('copies.update', { version: copy.version })}{/if}
        </p>
      </div>
      <button
        class="btn"
        {disabled}
        aria-label={t('copies.restoreFrom', { date: date(copy) })}
        onclick={() => onpick(copy)}
      >
        <Upload />{t('copies.restore')}
      </button>
    </li>
  {/each}
</ul>
