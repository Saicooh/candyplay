<script lang="ts">
  import {
    ArrowLeftRight,
    Bell,
    Blend,
    CalendarDays,
    LibraryBig,
    ListVideo,
    FolderSearch,
    Tags,
    ChartColumn,
    CheckCheck,
    CloudUpload,
    Crop,
    Link2,
    Dices,
    UsersRound,
    FolderSync,
    Files,
    FileText,
    GitMerge,
    History,
    Image,
    ListChecks,
    ListFilter,
    MessageCircle,
    SmilePlus,
    SkipForward,
    Sparkles,
    UserRound,
  } from '@lucide/svelte'
  import { onMount, tick, untrack } from 'svelte'
  import { locale, t } from '../lib/i18n'
  import { edition, releaseNotes, releases, type Highlight } from '../lib/news'
  import ResourceLink from '../settings/ResourceLink.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import NewsPreview from './NewsPreview.svelte'

  const pending = untrack(() => dialogs.pendingNews)
  const entries = pending ?? releases
  const multiple = entries.length > 1
  onMount(() => {
    if (pending) localStorage.setItem('news', edition)
  })

  let full = $state(false)
  let selected = $state(0)
  let notes = $state.raw<ReturnType<typeof releaseNotes>>([])
  let entry = $derived(notes[selected])
  const integrations = () => router.go('settings', 'integrations')
  const openLibrary = () => router.go('library')
  const features = {
    roomQueue: { icon: ListVideo, open: () => router.go('together') },
    collections: { icon: LibraryBig, open: () => dialogs.show('shelves') },
    yearInAnime: { icon: CalendarDays, open: () => statistics(true) },
    deband: { icon: Blend, open: () => router.go('settings', 'picture') },
    premieres: { icon: Bell, open: () => router.go('settings', 'library') },
    missingAhead: { icon: FolderSearch, open: () => dialogs.show('gaps') },
    canon: { icon: Tags, open: openLibrary },
    autoSkip: { icon: SkipForward, open: () => router.go('settings', 'playback') },
    photoCrop: { icon: Crop, open: () => router.go('together') },
    discordLink: { icon: Link2, open: integrations },
    reactions: { icon: SmilePlus, open: () => router.go('together') },
    photos: { icon: UserRound, open: () => router.go('together') },
    discordThumbs: { icon: Image, open: integrations },
    rooms: { icon: UsersRound, open: () => router.go('together') },
    roomChat: { icon: MessageCircle, open: () => router.go('together') },
    party: { icon: UsersRound, open: () => router.go('together') },
    foldersAuto: { icon: FolderSync, open: () => router.go('folders') },
    episodes: { icon: ListFilter, open: () => router.go('settings', 'playback') },
    merge: { icon: GitMerge, open: integrations },
    mergeLists: { icon: ArrowLeftRight, open: integrations },
    stats: { icon: ChartColumn, open: statistics },
    watched: { icon: CheckCheck, open: openLibrary },
    identify: { icon: Files, open: () => router.go('folders') },
    lists: { icon: ListChecks, open: () => router.go('lists') },
    roulette: { icon: Dices, open: () => dialogs.show('roulette') },
    sync: { icon: CloudUpload, open: integrations },
    copies: { icon: History, open: () => router.go('history') },
  }
  const groups = entries.map(({ version, highlights }) => ({
    version,
    items: highlights.map((name) => ({ name, Icon: features[name].icon })),
  }))
  let chosen = $state<Highlight>(groups[0].items[0].name)
  async function toggleNotes() {
    if (!full) {
      if (!notes.length) {
        const { default: changelog } = await import('../../CHANGELOG.md?raw')
        notes = releaseNotes(changelog, locale)
      }
      const group = groups.find((group) => group.items.some((item) => item.name === chosen))
      selected = Math.max(
        0,
        notes.findIndex((entry) => entry.version === group?.version),
      )
    }
    full = !full
    await tick()
    dialogs.element.querySelector<HTMLElement>('.highlights [aria-current]')?.focus()
  }
  function statistics(year = false) {
    if (preferences.dirty) return router.ask(() => statistics(year), { view: 'lists' })
    router.go('lists')
    router.showYear = year
    router.stats = true
  }
  function visit() {
    if (!['roulette', 'missingAhead', 'collections'].includes(chosen)) dialogs.close()
    void features[chosen].open()
  }
</script>

<div class={['news', { multiple, full }]}>
  {#if full}
    <div class="highlights">
      <div class="release">
        {#each notes as { version }, i}
          <button aria-current={i === selected ? 'true' : undefined} onclick={() => (selected = i)}>
            <FileText />{version}
          </button>
        {/each}
      </div>
    </div>
    {#key selected}
      <section class="notes" aria-labelledby="notes-title">
        <h2 id="notes-title">{t('news.release', { version: entry.version })}</h2>
        {#if entry.summary}<p>{entry.summary}</p>{/if}
        {#each entry.sections as section}
          {#if section.title}<h3>{section.title}</h3>{/if}
          <ul>
            {#each section.changes as change}
              <li>
                {#each change.split(/(\*\*[^*]+\*\*|\*[^*]+\*)/) as part}
                  {#if part.startsWith('**')}<strong>{part.slice(2, -2)}</strong
                    >{:else if part.startsWith('*')}<em>{part.slice(1, -1)}</em>{:else}{part}{/if}
                {/each}
              </li>
            {/each}
          </ul>
        {/each}
      </section>
    {/key}
  {:else}
    <div class="highlights">
      {#each groups as { version, items }}
        <div class="release" role="group" aria-label={version}>
          {#if multiple}<h3>{version}</h3>{/if}
          {#each items as { name, Icon }}
            <button aria-current={name === chosen ? 'true' : undefined} onclick={() => (chosen = name)}>
              <Icon />{t(`news.${name}.title`)}
            </button>
          {/each}
        </div>
      {/each}
    </div>
    <div class="shown">
      <div class="stage" inert aria-hidden="true">
        {#key chosen}<NewsPreview name={chosen} />{/key}
      </div>
      <div aria-live="polite" aria-atomic="true">
        <h2>{t(`news.${chosen}.title`)}</h2>
        <p>{t(`news.${chosen}.text`)}</p>
      </div>
    </div>
  {/if}
</div>
<div class="actions">
  {#if !pending}
    <button class="btn plain" onclick={toggleNotes}>
      {#if full}<Sparkles />{t('news.highlights')}{:else}<FileText />{t('news.allNotes')}{/if}
    </button>
  {:else}
    <ResourceLink target="changelog" title={t('news.githubHistory')} />
  {/if}
  <button class="btn plain" onclick={dialogs.close}>{t('settings.footer.done')}</button>
  {#if !full && (chosen !== 'roulette' || library.visible.length)}
    <button class="btn primary" onclick={visit}>{t(`news.${chosen}.open`)}</button>
  {/if}
</div>

<style>
  .news {
    display: grid;
    grid-template-columns: 13.5rem minmax(0, 1fr);
    gap: 1.6rem;
  }
  .full {
    grid-template-columns: 9rem minmax(0, 1fr);
  }
  .notes {
    height: min(27rem, 65dvh, 100dvh - 13rem);
    overflow: auto;
    scrollbar-width: thin;
    padding-right: 1rem;
    margin-bottom: 0.9rem;
    user-select: text;
  }
  .notes h2 {
    margin-top: 0;
    font-size: 1.2rem;
  }
  .notes p {
    margin: 0.4rem 0 0;
    line-height: 1.55;
  }
  .notes h3 {
    margin-top: 1.25rem;
    padding-top: 1rem;
    border-top: 1px solid var(--line);
  }
  .notes ul {
    list-style: none;
    padding: 0;
    margin: 0;
    line-height: 1.55;
    color: var(--secondary);
  }
  .notes li {
    margin-top: 0.85rem;
  }
  .notes strong {
    color: var(--fg);
    font-weight: 600;
  }
  .highlights {
    contain: size;
    overflow-y: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--muted) transparent;
    margin-bottom: 0.65rem;
  }
  .release {
    display: grid;
    gap: 0.4rem;
  }
  .multiple .highlights {
    scroll-padding-top: 2rem;
    padding-right: 0.35rem;
  }
  .multiple .release {
    gap: 0.1rem;
  }
  .release + .release {
    margin-top: 0.5rem;
  }
  .highlights h3 {
    position: sticky;
    top: 0;
    background: var(--panel);
    display: flex;
    align-items: center;
    gap: 0.7rem;
    padding: 0.15rem 0.85rem;
    font-size: 0.92rem;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .highlights h3::after {
    content: '';
    flex: 1;
    border-top: 1px solid var(--line);
  }
  .multiple .highlights button {
    min-height: 2.3rem;
    padding: 0.32rem 0.65rem;
    gap: 0.65rem;
  }
  .highlights button {
    outline-offset: -2px;
    justify-content: start;
    text-align: left;
    gap: 0.85rem;
    min-height: 3.2rem;
    padding: 0.5rem 0.95rem;
    border-radius: 0.7rem;
    color: var(--secondary);
  }
  .highlights button:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .highlights button[aria-current] {
    background: var(--active);
    color: var(--accent);
    font-weight: 600;
  }
  .shown {
    min-width: 0;
  }
  .stage {
    position: relative;
    container-type: size;
    height: min(21rem, 44dvh);
    border: 1px solid var(--line);
    border-radius: 0.85rem;
    overflow: hidden;
    background: radial-gradient(
      circle at 0 0,
      color-mix(in srgb, var(--pink) 26%, var(--panel)),
      var(--panel) 62%
    );
  }
  h2 {
    margin-top: 1.2rem;
  }
  .shown p {
    margin: 0.4rem 0 1.2rem;
    line-height: 1.55;
    min-height: 3.1em;
  }
  .actions {
    flex-wrap: wrap;
  }
  .actions > :global(:first-child) {
    margin-right: auto;
  }
  @media (max-width: 900px) {
    .news {
      column-gap: 1rem;
    }
    .highlights button {
      min-height: 2.6rem;
    }
    .shown p {
      min-height: 4.65em;
    }
    h2 {
      margin-top: 0.9rem;
    }
  }
  @media (max-height: 560px) {
    .highlights button {
      min-height: 2.35rem;
      padding-block: 0.3rem;
    }
    h2 {
      margin-top: 0.55rem;
    }
    .shown p {
      margin-bottom: 0.7rem;
    }
  }
</style>
