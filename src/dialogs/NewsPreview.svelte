<script lang="ts">
  import {
    ArrowRight,
    Bell,
    Check,
    CircleArrowUp,
    Download,
    UsersRound,
    FolderSync,
    FileSearch,
    ListVideo,
    Clapperboard,
    SkipForward,
    FileVideo,
    History,
    ListFilter,
    ListOrdered,
    Play,
    Split,
    Star,
    Undo2,
    Upload,
  } from '@lucide/svelte'
  import { artKey, demoArt, example, names } from '../lib/example'
  import { t } from '../lib/i18n'
  import { episodeName, seasonName } from '../lib/format'
  import type { Highlight } from '../lib/news'
  import Columns from '../parts/Columns.svelte'
  import Wheel from '../parts/Wheel.svelte'
  import { preferences } from '../state/preferences.svelte'

  let { name }: { name: Highlight } = $props()
  const episode = (n: number) => episodeName({ season: 1, episode: n })
  const scores = [0, 0, 1, 2, 4, 8, 16, 23, 14, 6].map((n, i) => ({ value: i + 1, n }))
</script>

<div class="scene">
  {#if name === 'party'}
    <div class="mini">
      <div class="line">
        <strong>{names[2]} · {episode(7)}</strong><span class="label"><UsersRound />3</span>
      </div>
      <progress value={43} max={100}></progress>
      <div class="line"><span><Play /> 10:18</span><strong>Luna · Sol · Leo</strong></div>
    </div>
  {:else if name === 'foldersAuto'}
    <div class="mini">
      <div class="line">
        <FolderSync /><strong class="copy">D:\Anime</strong><span class="label"
          ><Check />{t('one.watch')}</span
        >
      </div>
      {#each [11, 12] as n}<div class="line">
          <FileVideo /><strong class="copy">{names[0]} - {n}.mkv</strong><Check />
        </div>{/each}
    </div>
  {:else if name === 'libraryReview'}
    <div class="mini">
      <div class="line">
        <FileSearch /><strong class="copy">{t('one.gaps')}</strong><span class="label">{episode(4)}</span
        >
      </div>
      <div class="line">
        <FileVideo /><strong class="copy">{t('one.extras')}</strong><span>NCOP.mkv</span>
      </div>
      <div class="line">
        <Split /><strong class="copy">{t('one.review')}</strong><span>720p · 1080p</span>
      </div>
    </div>
  {:else if name === 'marathons' || name === 'continuations'}
    <div class="mini">
      <div class="line">
        {#if name === 'marathons'}<ListVideo />{:else}<Clapperboard />{/if}<strong class="copy"
          >{t(`news.${name}.title`)}</strong
        >
      </div>
      {#each [names[1], names[2]] as title, i}
        <div class="line">
          <img class="cover" src={'/art/' + artKey(title) + '.avif'} alt="" />
          <strong class="copy">{title}</strong><span class="label"
            >{name === 'marathons' ? episode(i + 1) : seasonName(2)}</span
          >
        </div>
      {/each}
    </div>
  {:else if name === 'playerTools'}
    <div class="mini">
      <div class="line">
        <UsersRound /><strong class="copy">{t('player.titles.cast')}</strong><span>AniList</span>
      </div>
      <div class="line">
        <SkipForward /><strong class="copy">{t('one.introWords')}</strong><span class="label"
          >opening, intro, op</span
        >
      </div>
      <div class="line">
        <SkipForward /><strong class="copy">{t('one.recapWords')}</strong><span class="label"
          >recap, resumen</span
        >
      </div>
    </div>
  {:else if name === 'episodes' || name === 'watched'}
    <div class="mini">
      <div class="line">
        <strong>{name === 'episodes' ? t('series.mainRemaining', { n: 1 }) : seasonName(1)}</strong>
        <span class="label">
          {#if name === 'watched'}<Check />{t('menus.watchedThrough')}
          {:else}<ListFilter />{t('series.allEpisodes')}{/if}
        </span>
      </div>
      <div class="tiles">
        {#each [demoArt.frame, demoArt.preview, demoArt.banner] as frame, i}
          <div>
            <div class="still">
              <img src={frame} alt="" />
              {#if name === 'watched'}
                {#if i < 2}<b><Check /></b>{/if}
              {:else if i === 0}<b class="mixed">{t('episode.mixed')}</b>
              {:else if i === 1}<b>{t('episode.filler')}</b>
              {:else}<b class="recap">{t('episode.recap')}</b>{/if}
            </div>
            <strong>{episode(i + 7)}</strong>
          </div>
        {/each}
      </div>
    </div>
  {:else if name === 'alerts' || name === 'lists'}
    <div class="mini">
      {#each [names[2], names[5], names[0]] as title, i}
        <div class="line">
          <img class="cover" src={'/art/' + artKey(title) + '.avif'} alt="" />
          <div class="copy"><strong>{title}</strong><small>{episode(7 + i)}</small></div>
          <span class="label">
            {#if name === 'lists'}<Star fill="currentColor" />{8 + i} / 10
            {:else if i === 0}<Play />{t('alerts.ready')}{:else}<Bell />{t('alerts.soon', {
                when: t('discovery.in', { time: i === 1 ? '2 h' : '6 h' }).toLowerCase(),
              })}{/if}
          </span>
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
  {:else if name === 'parts'}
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
  {:else if name === 'updates'}
    <div class="mini">
      <div class="line">
        <CircleArrowUp />
        <strong class="copy">{t('updates.available', { version: '0.10.1' })}</strong>
        <span class="label"><Download />{t('updates.now')}</span>
      </div>
    </div>
  {:else if name === 'mergeLists'}
    <div class="mini">
      {#each [names[0], names[2], names[5]] as title, i}
        <div class="line">
          <img class="cover" src={'/art/' + artKey(title) + '.avif'} alt="" />
          <strong class="copy">{title}</strong>
          <img class="service" src={i === 1 ? '/myanimelist.svg' : '/anilist.png'} alt="" />
          {t('artwork.episodes', { n: 4 + i })}<ArrowRight />
          <span>{t('artwork.episodes', { n: 7 + i })}</span>
        </div>
      {/each}
    </div>
  {:else if name === 'stats'}
    <div class="mini chart">
      <Columns title={t('lists.scores')} bars={scores} numbered />
    </div>
  {:else if name === 'identify'}
    <div class="mini">
      <div class="line"><strong>{t('identify.many.order')}</strong><ListOrdered /></div>
      {#each [7, 8, 9] as n}
        <div class="line item">
          <FileVideo /><strong class="copy"
            >{t('example.file', { season: '01', episode: '0' + n })}.mkv</strong
          >
          <ArrowRight /><span>{episode(n)}</span>
        </div>
      {/each}
    </div>
  {:else if name === 'roulette'}
    <div class="wheel">
      <Wheel
        options={example()
          .items.filter((m) => m.episode === 1)
          .slice(0, 8)}
      />
    </div>
  {:else if name === 'sync'}
    <div class="mini">
      <div class="line">
        <strong>{t('tracking.threshold')}</strong>
        <span>{t('settings.percent', { n: preferences.saved.syncPercent })}</span>
      </div>
      <progress max="100" value={preferences.saved.syncPercent}></progress>
      <div class="line">
        <img class="cover" src={demoArt.banner} alt="" />
        <div class="copy">
          <strong>{names[0]}</strong>
          <small>{t('tracking.sent', { episode: episode(7), service: 'AniList' })}</small>
        </div>
        <span class="label"><Undo2 />{t('tracking.undo')}</span>
      </div>
    </div>
  {:else if name === 'copies'}
    <div class="mini">
      {#each [t('format.today'), t('format.yesterday')] as date, i}
        <div class="line item">
          <History />
          <div class="copy">
            <strong>{date}</strong>
            <small>{t('copies.episodes', { n: 120 })}, {t('copies.watched', { n: 64 - 3 * i })}</small>
          </div>
          <span class="label"><Upload />{t('copies.restore')}</span>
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
    font-size: min(3.25cqw, 7.1cqh);
  }
  .mini {
    width: min(88%, 27em);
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
  .chart :global(ul) {
    min-height: 0;
    height: 48cqh;
    flex: none;
    margin-top: 0.5em;
  }
  .chart :global(p) {
    display: none;
  }
  .wheel {
    width: min(78cqh, 80cqw);
  }
  progress {
    width: 100%;
    accent-color: var(--accent);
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
    display: flex;
    left: 0.5em;
    top: 0.5em;
    padding: 0.2em 0.45em;
    border-radius: 0.35em;
    font-size: 0.78em;
    background: var(--bg);
    color: var(--accent);
  }
  b :global(svg) {
    width: 1.15em;
    height: 1.15em;
  }
  .recap {
    color: var(--info);
  }
  .mixed {
    color: color-mix(in srgb, #d99a2b 52%, var(--fg));
  }
</style>
