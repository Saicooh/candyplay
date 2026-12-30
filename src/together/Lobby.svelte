<script lang="ts">
  import {
    Check,
    CircleAlert,
    ClipboardPaste,
    Link,
    LogIn,
    Server,
    Settings2,
    Users,
    X,
  } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { createRoom, joinRoom } from '../commands/room.svelte'
  import { tintOf } from '../lib/artwork'
  import { episodeTitle } from '../lib/format'
  import { t } from '../lib/i18n'
  import { cleanName, NAME, readInvite, typed } from '../lib/rooms'
  import Artwork from '../parts/Artwork.svelte'
  import Still from '../parts/Still.svelte'
  import Segments from '../settings/Segments.svelte'
  import Swatches from '../settings/Swatches.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { room } from '../state/room.svelte'
  import { router } from '../state/router.svelte'
  import { colorNames, controls, doors } from './choices'
  import Seen from './Seen.svelte'

  let nameBox: HTMLInputElement
  let draftBox: HTMLInputElement
  let enter: HTMLButtonElement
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
  let letters = $derived(
    read.invite
      ? read.invite.code + read.invite.secret
      : read.problem === 'link'
        ? ''
        : typed(room.draft).slice(0, 16),
  )
  const kindOf = (letter: string) => letter && (/[A-HJKMNP-Z2-9]/.test(letter) ? 'full' : 'bad')
  let serverless = $derived(room.usual !== undefined && !room.server)
  let unreachable = $derived(!!read.invite && !server && serverless)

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
    if (introduce()) void createRoom(preferences.saved.roomDoor, preferences.saved.roomControl)
  }
  function join(e: SubmitEvent) {
    e.preventDefault()
    if (read.invite && !unreachable && introduce()) void joinRoom(read.invite)
  }
  async function paste() {
    draftBox.focus()
    try {
      room.draft = (await navigator.clipboard.readText()).trim()
      await tick()
      if (read.invite) enter.focus()
    } catch {
      notices.show(t('room.lobby.pasteHere'))
    }
  }
  // Someone who comes from an invitation only has to say who they are.
  $effect(() => {
    if (!room.invited) return
    void tick().then(() => {
      if (!cleanName(name)) return nameBox?.focus()
      enter?.focus({ preventScroll: true })
      enter?.form?.scrollIntoView({ block: 'nearest' })
    })
  })
</script>

<div class="heading"><h1>{t('places.together')}</h1></div>
{#if room.problem}
  <p class="problem" role="alert">
    <CircleAlert />{room.problem}
    <button class="icon" aria-label={t('app.dismiss')} onclick={() => (room.problem = '')}><X /></button>
  </p>
{/if}

<section class="hero banner me" style:--art-color={m ? tintOf(m.title, artwork.of(m)?.color) : color}>
  {#if m}<Artwork item={m} hero light={preferences.light} />{/if}
  <div class="who">
    <label for="room-name">{t('room.lobby.name')}</label>
    <input
      id="room-name"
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
    {#if nameless}<p id="room-nameless" role="alert">{t('room.lobby.needName')}</p>{/if}
    <Swatches
      label={t('room.lobby.color')}
      options={colorNames()}
      bind:value={() => color, (color) => room.introduce({ name: preferences.saved.roomName, color })}
    />
  </div>
  <figure>
    <figcaption>{t('room.lobby.seen')}</figcaption>
    <Seen who={{ name, color }} />
  </figure>
</section>

<div class={['ways', { invited: room.invited }]}>
  <form onsubmit={create}>
    <h2>{t('room.lobby.create')}</h2>
    {#if serverless}
      <p class="serverless"><Server />{t('room.lobby.noServer')}</p>
      <button type="button" class="btn" onclick={() => router.go('settings', 'integrations')}>
        <Settings2 />{t('room.lobby.toSettings')}
      </button>
    {:else}
      {#if room.wanted}
        <div class="wanted">
          <Still m={room.wanted} hidden={router.hidden(room.wanted)} />
          <span class="grow"><small>{t('room.lobby.wanted')}</small>{episodeTitle(room.wanted)}</span>
          <button
            type="button"
            class="icon"
            aria-label={t('room.lobby.unwanted')}
            title={t('room.lobby.unwanted')}
            onclick={() => (room.wanted = undefined)}><X /></button
          >
        </div>
      {/if}
      <div class="pick">
        <span>{t('room.door.title')}</span>
        <Segments
          label={t('room.door.title')}
          options={doors().slice(0, 2)}
          bind:value={preferences.saved.roomDoor}
        />
      </div>
      <div class="pick">
        <span>{t('room.control.title')}</span>
        <Segments
          label={t('room.control.title')}
          options={controls()}
          bind:value={preferences.saved.roomControl}
        />
      </div>
      <button class={['btn', { primary: !room.invited }]} disabled={room.usual === undefined}>
        <Users />{t('room.lobby.start')}
      </button>
    {/if}
  </form>
  <form onsubmit={join}>
    <h2>{t(room.invited ? 'room.lobby.invited' : 'room.lobby.join')}</h2>
    <div class="finder">
      <Link size={19} />
      <input
        bind:this={draftBox}
        bind:value={room.draft}
        aria-label={t('room.lobby.draft')}
        placeholder={t('room.lobby.draft')}
        aria-describedby="room-draft"
        aria-invalid={!!room.draft && !read.invite}
        autocomplete="off"
        autocapitalize="characters"
        spellcheck="false"
        oninput={() => (room.invited = false)}
      />
      {#if room.draft}
        <button
          type="button"
          aria-label={t('header.clearSearch')}
          onclick={() => {
            room.draft = ''
            room.invited = false
            draftBox.focus()
          }}><X size={19} /></button
        >
      {:else}
        <button type="button" class="paste" onclick={paste}
          ><ClipboardPaste size={18} />{t('room.lobby.paste')}</button
        >
      {/if}
    </div>
    <div class={['code', { whole: read.invite }]} aria-hidden="true">
      {#each Array(4) as _, group}
        <span
          >{#each Array(4) as _, i}<i class={kindOf(letters.charAt(group * 4 + i))}
              >{letters.charAt(group * 4 + i)}</i
            >{/each}</span
        >
      {/each}
    </div>
    <p
      id="room-draft"
      class={{
        wrong: room.draft && !read.invite && read.problem !== 'short',
        other: server && server !== room.server,
      }}
      role="status"
    >
      {#if unreachable}{t('room.lobby.noServerCode')}
      {:else if read.invite}
        {#if server && server !== room.server}<Server size={16} />{t('room.lobby.elsewhere', { server })}
        {:else}<Check size={16} />{t('room.lobby.right')}{/if}
      {:else if !room.draft.trim()}{t('room.lobby.hint')}
      {:else if read.problem === 'link'}{t('room.lobby.wrongLink')}
      {:else if read.problem === 'letters'}{t('room.lobby.letters')}
      {:else if read.problem === 'long'}{t('room.lobby.long')}
      {:else}{t('room.lobby.short', { n: 16 - letters.length })}{/if}
    </p>
    <button
      class={['btn', { primary: read.invite && !unreachable }]}
      bind:this={enter}
      disabled={!read.invite || unreachable}><LogIn />{t('room.lobby.enter')}</button
    >
  </form>
</div>

<style>
  .heading {
    margin-block: 1.1rem 1.2rem;
  }
  .problem {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    margin-bottom: 1rem;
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
  .me {
    height: auto;
    min-height: clamp(15rem, 36vh, 20rem);
    justify-content: space-between;
    gap: 2rem;
    padding: 1.8rem 4.5% 1.8rem 3.4%;
  }
  .me :global(.feature) {
    object-position: 50% 26%;
  }
  .who {
    width: min(29rem, 52%);
  }
  .who label {
    min-height: 0;
    margin: 0;
    justify-content: start;
    font-size: 1.04rem;
    cursor: text;
  }
  .who input {
    display: block;
    width: 100%;
    margin: 0.35rem 0 1.2rem;
    padding: 0.3rem 0 0.45rem;
    border: 0;
    border-bottom: 2px solid color-mix(in srgb, currentColor 32%, transparent);
    outline: 0;
    background: none;
    font-size: 2.35rem;
    font-weight: 600;
    letter-spacing: -0.035em;
    line-height: 1.2;
    text-overflow: ellipsis;
    user-select: text;
  }
  .who input:focus {
    border-color: var(--accent);
  }
  .who input::placeholder {
    color: color-mix(in srgb, currentColor 46%, transparent);
  }
  .who input[aria-invalid='true'] {
    border-color: var(--alert);
  }
  #room-nameless {
    margin: -0.7rem 0 0.7rem;
    color: var(--alert);
    font-weight: 600;
  }
  .who :global(.field) {
    flex-wrap: wrap;
    min-height: 0;
    margin: 0;
  }
  .who :global(.field small) {
    color: inherit;
    opacity: 0.75;
  }
  figure {
    display: grid;
    gap: 0.7rem;
    margin: 0;
  }
  figcaption {
    justify-self: start;
    padding: 0.2rem 0.7rem;
    border-radius: 1rem;
    background: #121118a6;
    color: #ececf1;
    font-size: 0.85rem;
  }
  .ways {
    display: grid;
    grid-template-columns: 1fr 1fr;
    margin-top: 1.7rem;
  }
  form {
    display: flex;
    flex-direction: column;
    align-items: start;
    gap: 1.1rem;
    min-width: 0;
    padding-right: clamp(1.5rem, 4vw, 4.5rem);
  }
  form + form {
    padding: 0 0 0 clamp(1.5rem, 4vw, 4.5rem);
    border-left: 1px solid var(--line);
  }
  form > .btn {
    min-height: 3.06rem;
    min-width: 12rem;
    margin-top: auto;
  }
  .pick {
    display: grid;
    gap: 0.5rem;
    width: 100%;
  }
  .pick :global(.segments) {
    grid-auto-columns: 1fr;
    grid-template-columns: 1fr 1fr !important;
  }
  .pick :global(button) {
    min-height: 2.8rem;
    font-size: 1rem;
  }
  .serverless {
    display: flex;
    gap: 0.9rem;
    color: var(--secondary);
    line-height: 1.5;
  }
  .wanted {
    display: flex;
    align-items: center;
    gap: 1rem;
    width: 100%;
  }
  .wanted :global(.thumb) {
    width: 6.6rem;
    flex: none;
  }
  .wanted span {
    font-weight: 600;
  }
  .wanted small {
    display: block;
  }
  .finder {
    width: 100%;
    height: 3.2rem;
  }
  .finder input {
    user-select: text;
  }
  .paste {
    color: var(--accent);
    font-size: 0.95rem;
    font-weight: 600;
  }
  .code {
    display: flex;
    gap: clamp(0.4rem, 1vw, 1rem);
    width: 100%;
  }
  .code span {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    flex: 1;
    gap: 0.25rem;
  }
  i {
    display: grid;
    place-items: center;
    height: 2.55rem;
    border-radius: 0.4rem;
    background: var(--control);
    font-style: normal;
    font-weight: 600;
    font-size: 1.05rem;
  }
  i:is(.full, .bad) {
    background: var(--hover);
  }
  i.bad {
    color: var(--alert);
  }
  .whole i {
    color: var(--accent);
    background: var(--active);
  }
  #room-draft {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-height: 1.4rem;
    overflow-wrap: anywhere;
  }
  #room-draft.wrong {
    color: var(--alert);
  }
  .code.whole + p:not(.other) {
    color: var(--info);
  }
  @media (max-width: 900px) {
    .me {
      min-height: 0;
      gap: 1.4rem;
      padding: 1.3rem 1.5rem;
    }
    .who {
      width: 50%;
    }
    .who input {
      font-size: 1.9rem;
      margin-bottom: 0.9rem;
    }
    .who :global(.colors) {
      gap: 0.6rem;
    }
    .who :global(.colors button) {
      width: 1.75rem;
      height: 1.75rem;
    }
  }
  @media (max-width: 735px) {
    .ways {
      grid-template-columns: 1fr;
      gap: 1.6rem;
    }
    form,
    form + form {
      padding: 0;
      border: 0;
    }
    form + form {
      padding-top: 1.6rem;
      border-top: 1px solid var(--line);
    }
    .invited form + form {
      order: -1;
      padding: 0 0 1.6rem;
      border: 0;
      border-bottom: 1px solid var(--line);
    }
  }
</style>
