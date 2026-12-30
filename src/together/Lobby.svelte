<script lang="ts">
  import {
    CircleAlert,
    ClipboardPaste,
    LogIn,
    Palette,
    Server,
    Settings2,
    UsersRound,
    X,
  } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { createRoom, joinRoom } from '../commands/room.svelte'
  import { tintOf } from '../lib/artwork'
  import { episodeTitle } from '../lib/format'
  import { t } from '../lib/i18n'
  import { cleanName, NAME, readInvite, shapeCode, typed } from '../lib/rooms'
  import Artwork from '../parts/Artwork.svelte'
  import Swatches from '../settings/Swatches.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { room } from '../state/room.svelte'
  import { router } from '../state/router.svelte'
  import { colorNames } from './choices'
  import Face from './Face.svelte'

  let nameBox: HTMLInputElement
  let codeBox: HTMLInputElement
  let palette: HTMLDivElement
  let enter: HTMLButtonElement | undefined = $state()
  let written = $state<string>()
  let nameless = $state(false)
  // The name of the connected list is only a suggestion until this person goes in.
  let name = $derived(written ?? (preferences.saved.roomName || cleanName(room.account)))
  let color = $derived(room.color)
  let m = $derived(
    room.wanted ?? (library.visible.find((s) => s.status === 'watching') ?? library.visible[0])?.current,
  )
  let read = $derived(readInvite(room.draft))
  let server = $derived(read.invite?.server)
  let serverless = $derived(room.usual !== undefined && !room.server)
  let unreachable = $derived(!!read.invite && !server && serverless)
  let missing = $derived(16 - typed(room.draft).length)

  function introduce() {
    if (!cleanName(name)) {
      nameless = true
      nameBox.focus()
      return false
    }
    room.introduce({ name, color })
    return true
  }
  function create(e: SubmitEvent) {
    e.preventDefault()
    if (room.invited) return enter?.click()
    if (serverless || room.usual === undefined) return
    if (introduce()) void createRoom(preferences.saved.roomDoor, preferences.saved.roomControl)
  }
  function join(e: SubmitEvent) {
    e.preventDefault()
    if (read.invite && !unreachable && introduce()) void joinRoom(read.invite)
  }
  function write(e: Event & { currentTarget: HTMLInputElement }) {
    const box = e.currentTarget
    const { text, caret } = shapeCode(box.value, box.selectionStart ?? box.value.length, room.usual)
    box.value = room.draft = text
    box.setSelectionRange(caret, caret)
    room.invited = false
  }
  async function paste() {
    codeBox.focus()
    try {
      const text = (await navigator.clipboard.readText()).trim()
      room.draft = shapeCode(text, text.length, room.usual).text
      await tick()
      if (read.invite) enter?.focus()
    } catch {
      notices.show(t('room.lobby.pasteHere'))
    }
  }
  function clear() {
    room.draft = ''
    room.invited = false
    codeBox.focus()
  }
  // Someone who comes from an invitation only has to say who they are.
  $effect(() => {
    if (room.invited) void tick().then(() => (cleanName(name) ? enter : nameBox)?.focus())
  })
</script>

{#if room.problem}
  <p class="problem" role="alert">
    <CircleAlert />{room.problem}
    <button class="icon" aria-label={t('app.dismiss')} onclick={() => (room.problem = '')}><X /></button>
  </p>
{/if}

<section class="hero banner" style:--art-color={m ? tintOf(m.title, artwork.of(m)?.color) : color}>
  {#if m}<Artwork item={m} hero light={preferences.light} />{/if}
  <div class="entry">
    <h1>{t(room.invited ? 'room.lobby.invited' : 'places.together')}</h1>
    {#if room.wanted && !room.invited}
      <p class="wanted">
        <span>{t('room.lobby.wanted', { episode: episodeTitle(room.wanted) })}</span>
        <button
          class="icon"
          aria-label={t('room.lobby.unwanted')}
          title={t('room.lobby.unwanted')}
          onclick={() => (room.wanted = undefined)}><X size={18} /></button
        >
      </p>
    {/if}
    <form class="me" onsubmit={create}>
      <div class="who">
        <button
          type="button"
          class="face"
          popovertarget="room-colors"
          aria-label={t('room.lobby.color')}
          title={t('room.lobby.color')}
          ><Face who={{ name, color }} size={3.7} /><i><Palette /></i></button
        >
        <div id="room-colors" class="popup" popover="auto" bind:this={palette}>
          <Swatches
            label={t('room.lobby.color')}
            options={colorNames()}
            bind:value={
              () => color,
              (color) => {
                room.introduce({ name: preferences.saved.roomName, color })
                palette.hidePopover()
              }
            }
          />
        </div>
        <label>
          <span>{t('room.lobby.name')}</span>
          <input
            bind:this={nameBox}
            value={name}
            maxlength={NAME}
            placeholder={t('room.lobby.placeholder')}
            autocomplete="off"
            spellcheck="false"
            aria-invalid={nameless}
            aria-describedby={nameless ? 'room-nameless' : undefined}
            oninput={(e) => {
              written = e.currentTarget.value
              nameless = false
              room.introduce({ name: written, color })
            }}
          />
        </label>
      </div>
      {#if nameless}<p id="room-nameless" class="wrong" role="alert">{t('room.lobby.needName')}</p>{/if}
      {#if room.invited}<!-- Nothing to choose: the code is already below. -->
      {:else if serverless}
        <p class="serverless"><Server />{t('room.lobby.noServer')}</p>
        <button type="button" class="btn" onclick={() => router.go('settings', 'integrations')}>
          <Settings2 />{t('room.lobby.toSettings')}
        </button>
      {:else}
        <button class={['btn', { primary: !read.invite }]} disabled={room.usual === undefined}>
          <UsersRound />{t('room.lobby.start')}
        </button>
      {/if}
    </form>
    <form class="guest" onsubmit={join}>
      <label for="room-code">{t(room.invited ? 'room.lobby.code' : 'room.lobby.join')}</label>
      <div class="line">
        <div class="finder">
          <input
            id="room-code"
            bind:this={codeBox}
            value={room.draft}
            placeholder="ABCD-EFGH-JKMN-PQRS"
            aria-describedby="room-hint"
            aria-invalid={!!room.draft && !read.invite && read.problem !== 'short'}
            autocomplete="off"
            autocapitalize="characters"
            spellcheck="false"
            oninput={write}
          />
          {#if room.draft}
            <button type="button" aria-label={t('header.clearSearch')} onclick={clear}
              ><X size={19} /></button
            >
          {/if}
        </div>
        {#if room.draft}
          <button
            class={['btn', { primary: read.invite && !unreachable }]}
            bind:this={enter}
            disabled={!read.invite || unreachable}><LogIn />{t('room.lobby.enter')}</button
          >
        {:else}
          <button type="button" class="btn" onclick={paste}
            ><ClipboardPaste />{t('room.lobby.paste')}</button
          >
        {/if}
      </div>
      <p
        id="room-hint"
        class={{ wrong: unreachable || (room.draft && !read.invite && read.problem !== 'short') }}
        role="status"
      >
        {#if unreachable}{t('room.lobby.noServerCode')}
        {:else if read.invite}
          {#if server && server !== room.server}{t('room.lobby.elsewhere', { server })}{/if}
        {:else if !room.draft}{:else if read.problem === 'link'}{t('room.lobby.wrongLink')}
        {:else if read.problem === 'letters'}{t('room.lobby.letters')}
        {:else if read.problem === 'long'}{t('room.lobby.long')}
        {:else}{t('room.lobby.short', { n: missing })}{/if}
      </p>
    </form>
  </div>
</section>

<style>
  .problem {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    margin-top: 0.4rem;
    padding: 0.55rem 0.6rem 0.55rem 1.2rem;
    border-radius: 0.8rem;
    background: color-mix(in srgb, var(--alert) 11%, var(--bg));
    color: var(--fg);
  }
  .problem > :global(svg) {
    color: var(--alert);
  }
  .problem .icon {
    margin-left: auto;
  }
  .hero {
    height: auto;
    min-height: calc(100% - 0.4rem);
    margin-top: 0.4rem;
  }
  .problem + .hero {
    min-height: calc(100% - 5rem);
    margin-top: 0.8rem;
  }
  .hero > :global(.feature) {
    width: 72%;
    object-position: 50% 30%;
  }
  .entry {
    display: flex;
    flex-direction: column;
    gap: 1.9rem;
    width: min(27.5rem, 100%);
    margin: 2rem 1.5rem 1.4rem 5.2%;
  }
  h1 {
    margin-bottom: -0.14em;
    padding-bottom: 0.14em;
    font-size: 2.6rem;
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 1.3rem;
  }
  .wanted {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    margin: -1.1rem 0 -0.5rem;
    color: inherit;
    font-size: 1.08rem;
  }
  .wanted span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .wanted .icon {
    color: inherit;
  }
  .who {
    display: flex;
    align-items: end;
    gap: 1.1rem;
  }
  .face {
    position: relative;
    flex: none;
    border-radius: 50%;
  }
  .face i {
    position: absolute;
    right: -0.35rem;
    bottom: -0.2rem;
    display: grid;
    place-items: center;
    width: 1.55rem;
    height: 1.55rem;
    border-radius: 50%;
    background: var(--panel);
    color: var(--secondary);
  }
  .face:hover i {
    color: var(--accent);
  }
  .face i :global(svg) {
    width: 0.95rem;
    height: 0.95rem;
  }
  #room-colors {
    inset: auto;
    width: auto;
    margin: 0.7rem 0 0;
    padding: 1rem 1.2rem;
    color: var(--fg);
    position-area: bottom span-right;
  }
  #room-colors :global(.field) {
    flex-direction: column;
    align-items: start;
    min-height: 0;
    margin: 0;
  }
  #room-colors :global(button) {
    padding: 0;
  }
  .who label {
    flex: 1;
    flex-direction: column;
    align-items: stretch;
    gap: 0;
    min-width: 0;
    min-height: 0;
    margin: 0;
    font-size: 0.98rem;
    cursor: text;
  }
  .who input {
    height: auto;
    padding: 0.1rem 0 0.3rem;
    border: 0;
    border-bottom: 2px solid color-mix(in srgb, currentColor 34%, transparent);
    border-radius: 0;
    outline: 0;
    background: none;
    color: inherit;
    font-size: 1.75rem;
    font-weight: 600;
    letter-spacing: -0.03em;
    line-height: 1.25;
    text-overflow: ellipsis;
    user-select: text;
    cursor: text;
  }
  .who input:focus {
    border-color: var(--accent);
  }
  input::placeholder {
    color: color-mix(in srgb, currentColor 48%, transparent);
  }
  .who input[aria-invalid='true'] {
    border-color: var(--alert);
  }
  .me > .btn {
    min-height: 3.3rem;
  }
  .guest {
    gap: 0.6rem;
  }
  .guest > label {
    min-height: 0;
    margin: 0;
    justify-content: start;
    font-size: 0.98rem;
    cursor: text;
  }
  .line {
    display: flex;
    gap: 0.6rem;
  }
  .finder {
    flex: 1;
    min-width: 0;
    height: 3.06rem;
    padding-right: 0.7rem;
    border-color: color-mix(in srgb, currentColor 26%, transparent);
    background: color-mix(in srgb, var(--bg) 52%, transparent);
    color: inherit;
  }
  .finder input {
    color: inherit;
    font:
      600 1.06rem Consolas,
      monospace;
    letter-spacing: 0.02em;
    text-overflow: ellipsis;
    user-select: text;
  }
  .finder:has([aria-invalid='true']) {
    border-color: var(--alert);
  }
  .line .btn {
    min-width: 7.6rem;
    padding-inline: 1rem;
  }
  #room-hint {
    min-height: 1.4rem;
    color: inherit;
    font-size: 0.95rem;
    opacity: 0.85;
    overflow-wrap: anywhere;
  }
  #room-hint.wrong,
  #room-nameless {
    color: var(--alert);
    font-weight: 600;
    opacity: 1;
  }
  #room-nameless {
    margin-top: -0.7rem;
  }
  .serverless {
    display: flex;
    gap: 0.9rem;
    color: inherit;
    line-height: 1.5;
  }
  @media (max-width: 900px) {
    .entry {
      margin: 1.3rem 1.5rem 0.9rem 2rem;
      gap: 1.3rem;
    }
    h1 {
      font-size: 2rem;
    }
    form {
      gap: 1rem;
    }
  }
</style>
