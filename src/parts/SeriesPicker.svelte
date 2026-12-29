<script lang="ts">
  import { CheckCircle2, Plus, Search } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { key } from '../lib/titles'
  import type { Series } from '../lib/types'
  import { library } from '../state/library.svelte'
  import Artwork from './Artwork.svelte'
  let {
    query = $bindable(),
    title = $bindable(),
    note,
  }: { query: string; title: string; note: (s: Series) => string } = $props()
  let q = $derived(key(query))
  let exact = $derived(library.titles.exact(q))
  let options = $derived.by(() => {
    const matches = q || !query.trim() ? library.titles.matching(q, 4) : []
    return exact ? [exact, ...matches.filter((s) => s !== exact).slice(0, 3)] : matches
  })
</script>

<div class="finder">
  <Search size={18} /><input
    aria-label={t('identify.name')}
    placeholder={t('identify.name')}
    bind:value={query}
    oninput={(event) => {
      const typed = key(event.currentTarget.value)
      title = typed ? (library.titles.exact(typed)?.title ?? '') : ''
    }}
  />
</div>
<div class="options" role="radiogroup" aria-label={t('fields.series')}>
  {#each options as s (s.title)}
    <button
      type="button"
      role="radio"
      aria-checked={title === s.title}
      onclick={() => (title = s.title)}
    >
      <div class="poster"><Artwork item={s.current} /></div>
      <span><b>{s.title}</b><small>{note(s)}</small></span>
      {#if title === s.title}<CheckCircle2 />{/if}
    </button>
  {/each}
  {#if query.trim() && !exact}
    <button
      type="button"
      role="radio"
      aria-checked={title === query.trim()}
      onclick={() => (title = query.trim())}
    >
      <Plus /><span>
        <b>{t('identify.create', { title: query.trim() })}</b>
      </span>
      {#if title === query.trim()}<CheckCircle2 />{/if}
    </button>
  {/if}
</div>
