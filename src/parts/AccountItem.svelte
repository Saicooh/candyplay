<script lang="ts">
  import { Play, Pencil, Star } from '@lucide/svelte'
  import { discovery } from '../discovery/state.svelte'
  import { nameOf } from '../discovery/anime'
  import { playOrLocate } from '../commands/playback.svelte'
  import { hueOf } from '../lib/artwork'
  import { episodeAt, type Row, maximum } from '../lib/lists'
  import { t, decimal } from '../lib/i18n'
  import { tag } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { trackers } from '../state/tracking.svelte'
  import { fadeImage } from './fadeImage'
  let { row, listing }: { row: Row; listing: boolean } = $props()
  let card = $derived(row.card)
  let title = $derived(nameOf(card))
  let poster = $derived(card.coverImage.extraLarge)
  let failed = $state('')
  let local = $derived(discovery.local.get(card.id))
  let resume = $derived(
    local && !local.finished && !library.unavailable(local.episode) ? local.episode : undefined,
  )
  const edit = () => dialogs.show('activity', { anime: card })
</script>

<article class={{ listing }}>
  <button
    class="card"
    data-series={local?.series.title ?? title}
    {title}
    onclick={() => dialogs.show('anime', { anime: card })}
    oncontextmenu={edit}
  >
    <div class="poster">
      {#if poster && poster !== failed}
        <img
          src={poster}
          alt=""
          loading="lazy"
          referrerpolicy="no-referrer"
          {@attach fadeImage(poster)}
          onerror={() => (failed = poster ?? '')}
        />
      {:else}
        <span class="sky" style:--hue={hueOf(title)}
          ><span class="moon"></span><span class="ridge"></span></span
        >
      {/if}
    </div>
    <h3>{title}</h3>
  </button>
  <div class="accounts">
    {#each row.accounts as { entry, provider, scale }}
      {const next = $derived(
        entry.status !== 'finished' ? episodeAt(local, entry.progress + 1) : undefined,
      )}
      <div class="account">
        <button class="account-info" onclick={edit} title={trackers[provider].name}>
          <img
            src={provider === 'mal' ? '/myanimelist.svg' : '/anilist.png'}
            alt={trackers[provider].name}
          />
          <span class="grow">
            <span class="numbers">
              <span>{t(`dialogs.activity.states.${entry.status}`)}</span>
              <b
                >{entry.progress}{#if entry.total}
                  / {entry.total}{/if}</b
              >
            </span>
            {#if entry.total}<span class="bar wide"
                ><i style:width={Math.min(100, (100 * entry.progress) / entry.total) + '%'}></i></span
              >{/if}
          </span>
          {#if entry.score}<span class="note" title={decimal(entry.score) + ' / ' + maximum(scale)}
              ><Star size={14} />{decimal(entry.score)}</span
            >{/if}
        </button>
        {#if next && !library.unavailable(next) && next.id !== resume?.id}
          <button
            class="remote"
            title={t('lists.next', { service: trackers[provider].name, n: next.episode })}
            aria-label={t('lists.next', { service: trackers[provider].name, n: next.episode })}
            onclick={() => next && playOrLocate(next)}><Play size={15} />{next.episode}</button
          >
        {/if}
      </div>
    {/each}
  </div>
  <div class="tools">
    {#if resume}
      <button class="btn" onclick={() => resume && playOrLocate(resume)} title={t('lists.localNext')}
        ><Play size={15} fill="currentColor" />{tag(resume)}</button
      >
    {:else if local && !local.finished}
      <small>{t(library.offline(local.episode) ? 'episode.offline' : 'episode.missing')}</small>
    {:else if local}
      <small>{t('status.finished')}</small>
    {/if}
    <button
      class="icon"
      aria-label={t('lists.edit', { title })}
      title={t('dialogs.activity.title')}
      onclick={edit}><Pencil size={17} /></button
    >
  </div>
</article>

<style>
  article {
    display: flex;
    flex-direction: column;
    min-width: 0;
    gap: 0.85rem;
  }
  .card h3 {
    margin-top: 0.75rem;
    overflow-wrap: anywhere;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .listing {
    display: grid;
    grid-template-columns: minmax(12rem, 1.15fr) minmax(18rem, 1fr) minmax(13rem, 0.6fr);
    align-items: center;
    gap: 2rem;
    border-bottom: 1px solid var(--line);
    padding: 0.78rem 0;
  }
  .listing .card {
    display: flex;
    align-items: center;
    gap: 1.2rem;
    justify-content: start;
  }
  .listing .card h3 {
    margin: 0;
  }
  .listing .poster {
    width: 3.75rem;
    flex: none;
    border-radius: 0.38rem;
  }
  .accounts {
    display: grid;
    gap: 0.66rem;
    min-width: 0;
  }
  .account,
  .account-info,
  .tools,
  .note,
  .numbers,
  .remote {
    display: flex;
    align-items: center;
  }
  .account-info {
    flex: 1;
    min-width: 0;
    font-size: 0.9rem;
    color: var(--secondary);
    text-align: left;
  }
  .account-info:hover,
  .remote {
    color: var(--accent);
  }
  .account img {
    width: 1.55rem;
    height: 1.55rem;
    border-radius: 0.35rem;
  }
  .grow {
    min-width: 0;
    flex: 1;
  }
  .numbers {
    justify-content: space-between;
    gap: 0.5rem;
    flex-wrap: wrap;
    line-height: 1.2;
  }
  .numbers b,
  .note {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    font-weight: 500;
  }
  .note,
  .remote {
    gap: 0.18rem;
  }
  .note {
    font-size: 0.85rem;
  }
  .bar {
    display: block;
    margin-top: 0.38rem;
  }
  .tools {
    justify-content: end;
    gap: 0.55rem;
    margin-top: auto;
  }
  .listing .tools {
    margin-top: 0;
  }
  .tools .btn {
    padding: 0 0.8rem;
    min-height: 2.4rem;
    font-size: 0.92rem;
  }
  .tools small {
    color: var(--muted);
  }
  .tools .icon {
    color: var(--secondary);
  }
  article:not(.listing) .tools {
    justify-content: space-between;
  }
  article:not(.listing) .tools .icon {
    margin-left: auto;
  }
  .remote {
    margin-left: 0.65rem;
    font-size: 0.88rem;
  }
  @media (max-width: 1050px) {
    .listing {
      gap: 1.2rem;
      grid-template-columns: minmax(11rem, 1fr) minmax(15rem, 1fr) auto;
    }
  }
  @media (max-width: 770px) {
    .listing {
      grid-template-columns: minmax(0, 1fr) auto;
      gap: 0.8rem;
    }
    .listing .accounts {
      grid-column: 1/-1;
    }
    .listing .tools {
      grid-column: 2;
      grid-row: 1;
    }
  }
</style>
