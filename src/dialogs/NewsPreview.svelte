<script lang="ts">
  import { ArrowRight, Bell, Check, ListFilter, Play, Split, History, Undo2 } from '@lucide/svelte'
  import { artKey, demoArt, names } from '../lib/example'
  import { t } from '../lib/i18n'
  import { episodeName, seasonName } from '../lib/format'
  import type { Highlight } from '../lib/news'
  let { name }: { name: Highlight } = $props()
  const episode = (n: number) => episodeName({ season: 1, episode: n })
</script>

<div class="scene">
  {#if name === 'episodes'}
    <div class="mini">
      <div class="line">
        <strong>{t('series.mainRemaining', { n: 1 })}</strong><span class="label"
          ><ListFilter />{t('series.allEpisodes')}</span
        >
      </div>
      <div class="tiles">
        {#each [demoArt.frame, demoArt.preview, demoArt.banner] as frame, i}
          <div>
            <div class="still">
              <img src={frame} alt="" />
              {#if i === 0}<b class="mixed">{t('episode.mixed')}</b>
              {:else if i === 1}<b>{t('episode.filler')}</b>
              {:else}<b class="recap">{t('episode.recap')}</b>{/if}
            </div>
            <strong>{episode(i + 7)}</strong>
          </div>
        {/each}
      </div>
    </div>
  {:else if name === 'alerts'}
    <div class="mini">
      {#each [names[2], names[5], names[0]] as title, i}
        <div class="line">
          <img class="cover" src={'/art/' + artKey(title) + '.avif'} alt="" />
          <div class="copy"><strong>{title}</strong><small>{episode(7 + i)}</small></div>
          <span class="label"
            >{#if i === 0}<Play />{t('alerts.ready')}{:else}<Bell />{t('alerts.soon', {
                when: t('discovery.in', { time: i === 1 ? '2 h' : '6 h' }).toLowerCase(),
              })}{/if}</span
          >
        </div>
      {/each}
    </div>
  {:else if name === 'merge'}
    <div class="mini">
      <div class="line">
        <strong>{names[0]}</strong><span class="label"><Check />{t('dialogs.merge.keep')} AniList</span>
      </div>
      {#each ['Candyplay', 'MyAnimeList', 'AniList'] as service, i}
        <div class="line">
          <img class="service" src={['/candy.svg', '/myanimelist.svg', '/anilist.png'][i]} alt="" />
          <strong class="copy">{service}</strong>
          {#if i < 2}{episode(i + 4)} <ArrowRight />{/if}<span>{episode(7)}</span>
        </div>
      {/each}
    </div>
  {:else if name === 'syncHistory'}
    <div class="mini">
      <div class="line"><strong>{t('dialogs.syncHistory.title')}</strong><History /></div>
      {#each ['AniList', 'MyAnimeList'] as service, i}
        <div class="line">
          <img class="service" src={i ? '/myanimelist.svg' : '/anilist.png'} alt="" />
          <div class="copy"><strong>{names[i]}</strong><small>{service} · {i + 4} → {i + 5}</small></div>
          <span class="label"><Undo2 />{t('tracking.undo')}</span>
        </div>
      {/each}
    </div>
  {:else}
    <div class="mini">
      <div class="line"><strong>{t('dialogs.parts.title')}</strong><Split /></div>
      {#each [0, 1, 2] as i}
        <div class="line item">
          <strong>{episode(12 * i + 1)}–{12 * i + 12}</strong><ArrowRight /><span
            >{seasonName(i + 1)} / 1–12</span
          >
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .scene {
    height: 100%;
    display: grid;
    place-items: center;
    font-size: min(3.25cqw, 7.6cqh);
  }
  .mini {
    width: 88%;
    padding: 1.15em;
    border-radius: 1em;
    background: var(--bg);
    box-shadow: 0 0.8em 2.5em #10101b2b;
    display: grid;
    gap: 0.7em;
  }
  .line,
  .label {
    display: flex;
    align-items: center;
    gap: 0.6em;
  }
  .mini .line {
    font-size: inherit;
    line-height: 1.25;
  }
  @container (max-height: 180px) {
    .scene .mini {
      padding: 0.75em 1em;
      gap: 0.42em;
      width: 77%;
    }
    .mini .cover {
      height: 2.6em;
    }
    .mini .tiles {
      width: 72%;
      margin-inline: auto;
    }
  }
  .line {
    justify-content: space-between;
  }
  .label,
  .item {
    background: var(--control);
    border-radius: 0.6em;
    padding: 0.48em 0.7em;
  }
  .label {
    font-size: 0.88em;
  }
  .line :global(svg) {
    width: 1.1em;
    height: 1.1em;
    color: var(--accent);
  }
  .copy {
    flex: 1;
    display: grid;
    gap: 0.12em;
  }
  strong {
    font-weight: 600;
  }
  small {
    color: var(--secondary);
  }
  span {
    color: var(--accent);
    font-weight: 600;
  }
  img {
    display: block;
    object-fit: cover;
    border-radius: 0.35em;
  }
  .cover {
    width: 2.25em;
    height: 2.9em;
  }
  .service {
    width: 1.55em;
    height: 1.55em;
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 0.6em;
  }
  .tiles strong {
    font-size: 0.85em;
  }
  .still {
    position: relative;
    margin-bottom: 0.3em;
  }
  .still img {
    width: 100%;
    aspect-ratio: 1.55;
  }
  b {
    position: absolute;
    left: 0.5em;
    top: 0.5em;
    padding: 0.2em 0.45em;
    border-radius: 0.35em;
    font-size: 0.78em;
    background: var(--bg);
    color: var(--accent);
  }
  .recap {
    color: var(--info);
  }
  .mixed {
    color: color-mix(in srgb, #d99a2b 52%, var(--fg));
  }
</style>
