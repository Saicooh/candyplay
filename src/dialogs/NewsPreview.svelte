<script lang="ts">
  import {
    ArrowRight,
    Bell,
    FolderSearch,
    Check,
    Copy,
    UsersRound,
    FolderSync,
    FileVideo,
    History,
    ListFilter,
    ListOrdered,
    Play,
    SkipForward,
    Star,
    Undo2,
    Upload,
  } from '@lucide/svelte'
  import { artKey, demoArt, example, names } from '../lib/example'
  import { t } from '../lib/i18n'
  import { episodeName, seasonName } from '../lib/format'
  import { reactions } from '../lib/reactions'
  import type { Highlight } from '../lib/news'
  import Columns from '../parts/Columns.svelte'
  import Wheel from '../parts/Wheel.svelte'
  import { preferences } from '../state/preferences.svelte'
  import Face from '../together/Face.svelte'

  let { name }: { name: Highlight } = $props()
  const episode = (n: number) => episodeName({ season: 1, episode: n })
  const guests = [
    { name: 'Luna', color: '#ff79a6' },
    { name: 'Sol', color: '#f0bf4c' },
    { name: 'Leo', color: '#579aff' },
  ]
  const drawings = import.meta.glob<string>('../assets/emoji/*.svg', {
    eager: true,
    query: '?url',
    import: 'default',
  })
  const drawing = (kind: string) => drawings[`../assets/emoji/${kind}.svg`]
  const mine = ['heart', 'rofl', 'skull', 'eyes', 'fire', 'popcorn']
  // Faces cut from the example covers, each from a different series.
  const faces = [
    { art: 'm3', cut: '258px 148px 76px 76px' },
    { art: 'm10', cut: '142px 122px 104px 104px' },
    { art: 'm1', cut: '229px 53px 153px 153px' },
  ]
  const scores = [0, 0, 1, 2, 4, 8, 16, 23, 14, 6].map((n, i) => ({ value: i + 1, n }))
</script>

<div class="scene">
  {#if name === 'premieres'}
    <div class="mini">
      <div class="line">
        <div class="line"><img class="mark" src="/candy.svg" alt="" /><strong>Candyplay</strong></div>
        <Bell />
      </div>
      <div class="line item">
        <img class="cover" src="/art/m3.avif" alt="" />
        <div class="copy">
          <strong>{names[5]} / {episode(8)}</strong>
          <small>{t('alerts.ready')}</small>
        </div>
        <Play />
      </div>
    </div>
  {:else if name === 'missingAhead'}
    <div class="mini">
      <div class="line"><strong>Detective Conan</strong><small>{episode(993)}</small></div>
      <div class="line item">
        <FolderSearch />
        <div class="copy">
          <strong>{t('one.gap', { n: 5 })}</strong>
          <span>996–998, 1001–1002</span>
        </div>
      </div>
    </div>
  {:else if name === 'canon'}
    <div class="mini">
      <strong>Detective Conan</strong>
      {#each [994, 995, 996] as n}
        <div class="line item">
          <FileVideo /><strong class="copy">{episode(n)}</strong>
          <span class:canon={n !== 996}>{t(n === 996 ? 'episode.filler' : 'episode.main')}</span>
        </div>
      {/each}
    </div>
  {:else if name === 'autoSkip'}
    <div class="mini">
      <strong>{t('dialogs.marks.title')}</strong>
      <div class="line">
        {t('dialogs.marks.intro')}
        <span class="label"><Play />{t('dialogs.marks.manual')}</span>
      </div>
      <div class="line">
        {t('dialogs.marks.ending')}
        <span class="label"><SkipForward />{t('dialogs.marks.auto')}</span>
      </div>
    </div>
  {:else if name === 'reactions'}
    <div class="mini">
      <div class="keys">
        {#each mine as kind, i}<div><img src={drawing(kind)} alt="" />{i + 1}</div>{/each}
      </div>
      <div class="emojis">
        {#each reactions.filter((kind) => !mine.includes(kind)).slice(0, 18) as kind}
          <img src={drawing(kind)} alt="" />
        {/each}
      </div>
    </div>
  {:else if name === 'photoCrop'}
    <div class="mini crop">
      <img src="/art/m3.avif" alt="" style:object-view-box="xywh({faces[0].cut})" />
      <div class="time">Zoom <progress value={40} max={100}></progress> 2×</div>
    </div>
  {:else if name === 'photos'}
    <div class="mini photos">
      {#each guests as who, i}
        <div>
          <img
            src={`/art/${faces[i].art}.avif`}
            alt=""
            style:object-view-box="xywh({faces[i].cut})"
            style:border-color={who.color}
          />
          <strong>{who.name}</strong>
        </div>
      {/each}
    </div>
  {:else if name === 'discordThumbs' || name === 'discordLink'}
    <div class="mini">
      <div class="activity">
        <img src="/art/azumanga-ep02.avif" alt="" />
        <div>
          <small>Candyplay</small>
          <strong>Azumanga Daioh</strong>
          <small>{episode(2)}</small>
          {#if name === 'discordLink'}
            <span class="label">View on MyAnimeList</span>
          {:else}
            <div class="time">10:18<progress value={43} max={100}></progress>24:00</div>
          {/if}
        </div>
      </div>
    </div>
  {:else if name === 'rooms'}
    <div class="mini">
      <div class="line">
        <div class="guests">
          {#each guests as who}<Face {who} size={2} />{/each}
        </div>
        <span class="label"><Copy />ABCD-EFGH-JKMN-PQRS</span>
      </div>
      <strong>{t('room.pick.title')}</strong>
      <div class="picks">
        {#each [0, 2, 5, 1, 4, 9] as n}<img src={'/art/' + artKey(names[n]) + '.avif'} alt="" />{/each}
      </div>
    </div>
  {:else if name === 'roomChat'}
    <div class="video">
      <img src={demoArt.frame} alt="" />
      <div class="talk">
        <div>
          <Face who={guests[0]} size={1.8} />
          <p><b style:color={guests[0].color}>Luna</b>{t('room.lobby.hello')}</p>
        </div>
      </div>
      <div class="reactions"><i>❤️</i><i>😂</i><i>🔥</i><i>👏</i><i>😮</i></div>
    </div>
  {:else if name === 'party'}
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
  {:else if name === 'lists'}
    <div class="mini">
      {#each [names[2], names[5], names[0]] as title, i}
        <div class="line">
          <img class="cover" src={'/art/' + artKey(title) + '.avif'} alt="" />
          <div class="copy"><strong>{title}</strong><small>{episode(7 + i)}</small></div>
          <span class="label">
            <Star fill="currentColor" />{8 + i} / 10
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
  .mark {
    width: 1.8em;
    height: 1.5em;
    object-fit: contain;
  }
  .canon {
    color: color-mix(in srgb, #35ba92 58%, var(--fg));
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
  .guests {
    display: flex;
  }
  .guests > :global(* + *) {
    margin-left: -0.45rem;
  }
  .picks {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 0.6em;
  }
  .picks img {
    width: 100%;
    height: auto;
    aspect-ratio: 0.71;
  }
  .keys,
  .emojis {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 0.5em;
    justify-items: center;
  }
  .keys > div {
    display: grid;
    justify-items: center;
    gap: 0.25em;
    width: 100%;
    padding: 0.45em 0 0.35em;
    border-radius: 0.6em;
    background: var(--control);
    color: var(--secondary);
    font-size: 0.9em;
  }
  .keys img {
    width: 2.1em;
  }
  .emojis img {
    width: 1.75em;
  }
  .crop {
    justify-items: center;
  }
  .crop .time {
    width: 75%;
  }
  .crop img {
    width: 7em;
    height: 7em;
    border: 0.2em solid var(--accent);
    border-radius: 50%;
  }
  .photos {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .photos > div {
    display: grid;
    justify-items: center;
    gap: 0.5em;
  }
  .photos img {
    width: 5.8em;
    height: 5.8em;
    border: 0.22em solid;
    border-radius: 50%;
  }
  .activity {
    display: flex;
    align-items: center;
    gap: 1em;
  }
  .activity > img {
    width: 7.5em;
    height: 7.5em;
    border-radius: 0.6em;
  }
  .activity > div {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 0.25em;
  }
  .time {
    display: flex;
    align-items: center;
    gap: 0.6em;
    font-size: 0.85em;
    color: var(--secondary);
  }
  .video {
    position: relative;
    width: min(88%, 138cqh);
    overflow: hidden;
    border-radius: 1em;
    box-shadow: 0 0.8em 2.5em #10101b2b;
  }
  .video > img {
    width: 100%;
    aspect-ratio: 1.78;
    border-radius: 0;
  }
  .talk {
    position: absolute;
    left: 1em;
    bottom: 1em;
  }
  .talk > div {
    display: flex;
    align-items: center;
    gap: 0.6em;
    padding: 0.5em 0.9em 0.5em 0.55em;
    border-radius: 0.8em;
    background: #121118d9;
    color: white;
  }
  .talk p {
    min-height: 0;
    margin: 0;
    color: white;
    line-height: 1.3;
  }
  .talk b {
    position: static;
    padding: 0;
    background: none;
    font-size: 0.85em;
  }
  .reactions i {
    position: absolute;
    font:
      2em / 1 'Segoe UI Emoji',
      sans-serif;
    filter: drop-shadow(0 0.1em 0.15em #0006);
  }
  .reactions i:nth-child(1) {
    right: 28%;
    top: 14%;
    font-size: 2.6em;
    rotate: -8deg;
  }
  .reactions i:nth-child(2) {
    right: 11%;
    top: 26%;
    rotate: 10deg;
  }
  .reactions i:nth-child(3) {
    right: 24%;
    top: 48%;
    font-size: 2.3em;
  }
  .reactions i:nth-child(4) {
    right: 8%;
    top: 58%;
    rotate: -12deg;
  }
  .reactions i:nth-child(5) {
    right: 19%;
    top: 76%;
    font-size: 1.7em;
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
