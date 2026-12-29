<script lang="ts">
  import { ListChecks, RefreshCw, Dices, Settings2 } from '@lucide/svelte'
  import { arrows } from '../commands/keys'
  import { nameOf } from '../discovery/anime'
  import { discovery } from '../discovery/state.svelte'
  import { states, type WatchState } from '../lib/activity'
  import { combine, updated, maximum, type Provider, type Row } from '../lib/lists'
  import { key } from '../lib/titles'
  import { t, locale } from '../lib/i18n'
  import { library } from '../state/library.svelte'
  import { lists } from '../state/tracking.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { PAGE, router } from '../state/router.svelte'
  import More from '../parts/More.svelte'
  import Layouts from '../parts/Layouts.svelte'
  import ListStatus from '../parts/ListStatus.svelte'
  import AccountItem from '../parts/AccountItem.svelte'
  import Statistics from '../parts/Statistics.svelte'

  let source = $state<'all' | Provider>('all')
  let status = $state<'all' | WatchState>('watching')
  let sort = $state('latest')
  let local = $state(false)
  let listing = $state(localStorage.getItem('accountLayout') !== 'grid')
  let limit = $state(PAGE)
  let connected = $derived(lists.filter((l) => l.accountId))
  let busy = $derived(connected.some((l) => l.loading))
  let pool = $derived(combine(connected).filter((row) => discovery.visible(row.card)))
  const collator = new Intl.Collator(locale, { numeric: true })
  let rows = $derived.by(() => {
    const query = key(router.listQuery)
    const values = pool.flatMap(({ card, accounts }) => {
      if (local && !discovery.local.has(card.id)) return []
      if (query && !Object.values(card.title).some((v) => v && key(v).includes(query))) return []
      const selected = accounts.filter(
        (a) => source === 'all' || connected.length < 2 || source === a.provider,
      )
      if (!selected.some((a) => status === 'all' || a.entry.status === status)) return []
      return [{ card, accounts: selected }]
    })
    const value = (r: Row) =>
      sort === 'name'
        ? 0
        : sort === 'year'
          ? (r.card.startDate.year ?? 0)
          : Math.max(
              ...r.accounts
                .filter((a) => status === 'all' || a.entry.status === status)
                .map((a) => (sort === 'score' ? a.entry.score / maximum(a.scale) : updated(a))),
            )
    return values.sort((a, b) => value(b) - value(a) || collator.compare(nameOf(a.card), nameOf(b.card)))
  })
  function showStatus(provider: Provider, value: WatchState) {
    source = provider
    status = value
    local = false
    router.listQuery = ''
    router.stats = false
    router.body.scrollTop = 0
  }
  function layout(value: boolean) {
    listing = value
    localStorage.setItem('accountLayout', value ? 'list' : 'grid')
  }
</script>

<div class="heading">
  <h1>{t('places.lists')}</h1>
  <div class="tabs">
    <button
      class={{ active: !router.stats }}
      aria-pressed={!router.stats}
      onclick={() => (router.stats = false)}>{t('lists.series')}</button
    >
    <button
      class={{ active: router.stats }}
      aria-pressed={router.stats}
      onclick={() => (router.stats = true)}>{t('lists.stats')}</button
    >
  </div>
  {#if library.visible.length}
    <button class="btn" onclick={() => dialogs.show('roulette')}
      ><Dices />{t('dialogs.roulette.title')}</button
    >
  {/if}
  {#if connected.length}
    <button
      class="icon"
      title={t('lists.refresh')}
      aria-label={t('lists.refresh')}
      disabled={busy}
      onclick={() => connected.forEach((l) => l.refresh())}><RefreshCw size={18} /></button
    >
  {/if}
</div>
{#if !router.stats && !connected.length}
  <div class="empty">
    <ListChecks />
    {#if lists.some((l) => l.busy)}
      <h2>{t('dialogs.activity.loading')}</h2>
    {:else}
      <h2>{t('lists.connect')}</h2>
      <button class="btn primary" onclick={() => router.go('settings', 'integrations')}
        ><Settings2 />{t('settings.sections.integrations')}</button
      >
    {/if}
  </div>
{:else if !router.stats}
  <div class="filters actions">
    <select aria-label={t('library.show')} bind:value={status}>
      <option value="all">{t('filters.all')}</option>
      {#each states as state}<option value={state}>{t(`dialogs.activity.states.${state}`)}</option
        >{/each}
    </select>
    {#if connected.length > 1}
      <select aria-label={t('lists.account')} bind:value={source}>
        <option value="all">{t('lists.both')}</option>
        {#each connected as list}<option value={list.provider}>{list.name}</option>{/each}
      </select>
    {/if}
    <label><input type="checkbox" class="tick" bind:checked={local} />{t('lists.inLibrary')}</label>
    <div class="actions order">
      <span>{t('lists.count', { n: rows.length })}</span>
      <select aria-label={t('library.sort')} bind:value={sort}>
        <option value="latest">{t('lists.latest')}</option>
        <option value="name">{t('library.name')}</option>
        <option value="score">{t('lists.score')}</option>
        <option value="year">{t('discovery.year')}</option>
      </select>
      <Layouts {listing} choose={layout} />
    </div>
  </div>
{/if}
<ListStatus />
{#if router.stats}
  <Statistics choose={showStatus} />
{:else if connected.length}
  {#if rows.length}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class={{ shelf: !listing }} onkeydown={arrows}>
      {#each rows.slice(0, limit) as row (row.card.id)}
        <AccountItem {row} {listing} />
      {/each}
    </div>
    {#if rows.length > limit}{#key limit}<More onmore={() => (limit += PAGE)} />{/key}{/if}
  {:else if !busy && !connected.some((l) => l.error)}
    <div class="empty">
      <ListChecks />
      <h2>{t('discovery.noResults')}</h2>
      {#if pool.length}<button
          class="btn"
          onclick={() => {
            status = 'all'
            local = false
            source = 'all'
            router.listQuery = ''
          }}>{t('library.viewAll')}</button
        >
      {:else}<button class="btn" onclick={() => router.go('explore')}>{t('places.explore')}</button>{/if}
    </div>
  {/if}
{/if}

<style>
  .heading,
  .filters {
    flex-wrap: wrap;
  }
  .filters {
    margin-bottom: 1.35rem;
    gap: 1.1rem;
  }
  .filters span {
    color: var(--muted);
  }
  .order {
    margin-left: auto;
  }
  .filters label {
    margin: 0;
    gap: 0.55rem;
    cursor: pointer;
    font-size: 0.95rem;
  }
  .heading .tabs {
    margin-left: 1.2rem;
  }
  .heading .tabs + .icon {
    margin-left: auto;
  }
  @media (max-width: 850px) {
    .heading .tabs {
      margin-left: 0;
    }
    .filters {
      gap: 0.75rem;
    }
  }
</style>
