<script lang="ts">
  import { onMount } from 'svelte'
  import { BookmarkPlus, ChevronRight } from '@lucide/svelte'
  import { seasonIds } from '../lib/activity'
  import { continuations } from '../lib/continuations'
  import { t } from '../lib/i18n'
  import { linkedCards } from '../discovery/links'
  import { nameOf, savedKey } from '../discovery/anime'
  import { discovery, Resource } from '../discovery/state.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { lists, observeLists, onList } from '../state/tracking.svelte'

  onMount(observeLists)
  let ids = $derived(
    library.visible.flatMap((s) => {
      if (s.status !== 'finished') return []
      const last = s.items.filter((m) => m.season > 0).at(-1)
      const id = last && seasonIds(artwork.of(last)).anilist
      return id ? [id] : []
    }),
  )
  const feed = new Resource((signal) =>
    ids.length && preferences.saved.metadata && !library.sample
      ? linkedCards(ids, signal, true)
      : undefined,
  )
  let waiting = $derived(lists.some((l) => l.accountId && l.loading))
  let choices = $derived(
    continuations(
      feed.data ?? [],
      (c) =>
        !discovery.visible(c) ||
        discovery.local.has(c.id) ||
        discovery.planned.has(savedKey(c)) ||
        onList(c),
    ),
  )
</script>

{#if !preferences.saved.metadata || !ids.length || library.sample}
  <p>{t('one.needSeries')}</p>
{:else if feed.error}
  <p>{feed.error}</p>
  <button class="btn plain" onclick={feed.retry}>{t('actions.retry')}</button>
{:else if feed.busy || waiting}
  <p role="status">{t('one.checking')}</p>
{:else if lists.some((l) => l.accountId && l.error)}
  <p>{t('one.listsError')}</p>
{:else}
  {#each choices as { anime, source } (anime.id)}
    <article>
      <button class="detail" onclick={() => dialogs.show('anime', { anime })}>
        {#if anime.coverImage.extraLarge}<img
            src={anime.coverImage.extraLarge}
            alt=""
            loading="lazy"
            referrerpolicy="no-referrer"
          />{/if}
        <span
          ><strong>{nameOf(anime)}</strong><small>{t('one.because', { title: nameOf(source) })}</small
          ></span
        ><ChevronRight />
      </button>
      <button
        class="icon"
        aria-label={t('one.plan')}
        title={t('one.plan')}
        onclick={() => discovery.toggle(anime)}><BookmarkPlus /></button
      >
    </article>
  {:else}<p>{t('one.noSequels')}</p>{/each}
{/if}

<style>
  article,
  .detail {
    display: flex;
    align-items: center;
    gap: 1rem;
  }
  article {
    padding: 0.6rem 0;
  }
  .detail {
    flex: 1;
    text-align: left;
    min-width: 0;
  }
  span {
    flex: 1;
    overflow-wrap: anywhere;
  }
  small {
    display: block;
    color: var(--muted);
    margin-top: 0.35rem;
  }
  img {
    width: 3.8rem;
    aspect-ratio: 2/3;
    object-fit: cover;
    border-radius: 0.5rem;
  }
  button:hover {
    color: var(--accent);
  }
</style>
