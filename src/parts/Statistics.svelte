<script lang="ts">
  import { Clock, Star, MonitorPlay } from '@lucide/svelte'
  import { states, type WatchState } from '../lib/activity'
  import { maximum } from '../lib/lists'
  import { locale, t } from '../lib/i18n'
  import { lists } from '../state/tracking.svelte'
  import { library } from '../state/library.svelte'

  const format = new Intl.NumberFormat(locale)
  const time = (seconds: number) =>
    t('lists.time', {
      hours: format.format(Math.floor(seconds / 3600)),
      minutes: Math.floor((seconds % 3600) / 60),
    })
  let local = $derived.by(() => {
    const episodes = library.visible.flatMap((s) => s.items)
    return {
      episodes: episodes.filter((e) => e.watched).length,
      seconds: episodes.reduce(
        (n, e) => n + (e.variants ?? [e]).reduce((v, m) => v + (m.seconds ?? 0), 0),
        0,
      ),
      states: library.visible.map((s) => s.status),
    }
  })
</script>

{#snippet distribution(items: WatchState[], remote: boolean)}
  <div class="distribution">
    {#each states as status}
      {#if remote || !['dropped', 'rewatching'].includes(status)}
        {const count = $derived(items.filter((s) => s === status).length)}
        <div>
          <span>{t(`dialogs.activity.states.${status}`)}</span>
          <span class="bar wide"><i style:width={(100 * count) / (items.length || 1) + '%'}></i></span>
          <b>{format.format(count)}</b>
        </div>
      {/if}
    {/each}
  </div>
{/snippet}
<div class="stats">
  <section>
    <h2><MonitorPlay />{t('places.mine')}</h2>
    <p>{t('lists.count', { n: local.states.length })}</p>
    <div class="figures">
      <strong>{format.format(local.episodes)}<small>{t('lists.watched')}</small></strong>
      <strong>{time(local.seconds)}<small>{t('lists.actual')}</small></strong>
    </div>
    {@render distribution(local.states, false)}
    <p class="help">{t('lists.measured')}</p>
  </section>
  {#each lists.filter((l) => l.accountId) as list (list.provider)}
    {const scored = $derived(list.entries.filter((e) => e.score > 0))}
    {const average = $derived(scored.reduce((s, e) => s + e.score, 0) / scored.length)}
    {const minutes = $derived(
      list.entries.reduce((s, e) => s + e.progress * (e.minutes ?? 0), 0),
    )}
    <section>
      <h2>
        <img src={list.provider === 'mal' ? '/myanimelist.svg' : '/anilist.png'} alt="" />{list.name}
      </h2>
      <p>{list.user} / {t('lists.count', { n: list.entries.length })}</p>
      <div class="figures">
        <strong
          >{format.format(list.entries.reduce((s, e) => s + e.progress, 0))}<small
            >{t('lists.watched')}</small
          ></strong
        >
        <strong
          >{#if scored.length}<span
              ><Star size={16} />{average.toLocaleString(locale, { maximumFractionDigits: 2 })} / {maximum(
                list.scale,
              )}</span
            >{:else}–{/if}<small>{t('lists.average')}</small></strong
        >
      </div>
      {@render distribution(
        list.entries.map((e) => e.status),
        true,
      )}
      {#if minutes}<p class="help">
          <Clock size={15} />{t('lists.estimate', { time: time(minutes * 60) })}
        </p>{/if}
    </section>
  {/each}
</div>

<style>
  .stats {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 23rem), 1fr));
    gap: var(--gap);
    align-items: start;
  }
  section {
    background: var(--panel);
    padding: 1.55rem;
    border: 1px solid var(--line);
    border-radius: 1rem;
  }
  h2,
  strong span,
  .help {
    display: flex;
    align-items: center;
    gap: 0.58rem;
  }
  h2 img {
    width: 1.6rem;
    border-radius: 0.35rem;
  }
  p {
    font-size: 0.94rem;
    margin-top: 0.5rem;
    overflow-wrap: anywhere;
  }
  .help {
    margin-top: 1.55rem;
    line-height: 1.5;
  }
  .figures {
    display: flex;
    gap: 1.8rem;
    flex-wrap: wrap;
    margin: 1.65rem 0;
  }
  strong {
    font-size: 1.5rem;
    letter-spacing: -0.025em;
  }
  strong span :global(svg),
  h2 :global(svg) {
    color: var(--accent);
  }
  small {
    display: block;
    color: var(--secondary);
    font-size: 0.92rem;
    font-weight: 400;
    letter-spacing: normal;
  }
  .distribution {
    display: grid;
    gap: 1rem;
  }
  .distribution div {
    display: grid;
    grid-template-columns: 8rem 1fr 3rem;
    gap: 0.7rem;
    align-items: center;
    font-size: 0.94rem;
    color: var(--secondary);
  }
  .distribution b {
    text-align: right;
    color: var(--fg);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .bar {
    height: 0.45rem;
  }
</style>
