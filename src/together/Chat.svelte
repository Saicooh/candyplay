<script lang="ts">
  import { ArrowDown, SendHorizontal } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { playback } from '../commands/playback.svelte'
  import { locale, t } from '../lib/i18n'
  import { episodeTitle } from '../lib/format'
  import { blocks, MESSAGE, reactions, type Happening, type Reaction, type Said } from '../lib/rooms'
  import { room } from '../state/room.svelte'
  import Face from './Face.svelte'

  let list: HTMLOListElement
  let box: HTMLInputElement
  let text = $state('')
  let below = $state(true)
  let lost = $derived(room.view?.status !== 'in')
  let shown = $derived(blocks(room.log))
  const time = new Intl.DateTimeFormat(locale, { hour: 'numeric', minute: '2-digit' })

  const own = (said: Said) => said.from === room.view?.me
  const toEnd = () => list.scrollTo({ top: list.scrollHeight })
  function say(e: SubmitEvent) {
    e.preventDefault()
    const message = text.trim()
    if (!message || lost) return
    room.sent = message
    text = ''
    below = true
    void room.send({ type: 'say', text: message })
  }
  function told({ what, name, episode }: Happening) {
    if (what === 'episode' && episode) {
      const it = episodeTitle(episode)
      return name ? t('room.chat.put', { name, episode: it }) : t('room.chat.now', { episode: it })
    }
    return t(
      what === 'came' ? 'room.chat.came' : what === 'went' ? 'room.chat.went' : 'room.chat.host',
      {
        name,
      },
    )
  }
  $effect(() => {
    room.log
    if (below) void tick().then(toEnd)
  })
  // A message that was sent too fast goes back to the field.
  $effect(() => {
    if (!room.rejected) return
    text ||= room.rejected
    room.rejected = ''
  })
  $effect(() => {
    if (room.unread && !playback.active) room.unread = 0
  })
</script>

<section class="chat" aria-label={t('room.chat.title')}>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_to_interactive_role -->
  <ol
    bind:this={list}
    role="log"
    aria-label={t('room.chat.title')}
    tabindex="0"
    onscroll={() => (below = list.scrollHeight - list.scrollTop - list.clientHeight < 40)}
  >
    {#each shown as block (block.key)}
      {#if block.happened}
        <li class="happened">{told(block.happened)}</li>
      {:else if block.reacted}
        <li class="reacted">
          {#each block.reacted as { name, react, times } (name + react)}
            <span
              >{reactions[react]}
              {name}{#if times > 1}<b>×{times}</b>{/if}</span
            >
          {/each}
        </li>
      {:else if block.said}
        <li class={['said', { own: own(block.said) }]} style:--tone={block.said.color}>
          {#if !own(block.said)}<Face who={block.said} size={2} />{/if}
          <div>
            <small
              >{#if !own(block.said)}<b>{block.said.name}</b>{/if}<time>{time.format(block.at)}</time
              ></small
            >
            {#each block.texts as line}<p>{line}</p>{/each}
          </div>
        </li>
      {/if}
    {:else}
      <li class="nobody">{t('room.chat.empty')}</li>
    {/each}
  </ol>
  {#if !below}
    <button class="btn latest" onclick={toEnd}><ArrowDown size={16} />{t('room.chat.latest')}</button>
  {/if}
  <div class="reactions" role="group" aria-label={t('room.chat.reactions')}>
    {#each Object.keys(reactions) as Reaction[] as kind}
      <button
        title={t(`room.reactions.${kind}`)}
        aria-label={t(`room.reactions.${kind}`)}
        disabled={lost}
        onclick={() => room.send({ type: 'react', kind })}>{reactions[kind]}</button
      >
    {/each}
  </div>
  <form class="finder" onsubmit={say}>
    <input
      bind:this={box}
      bind:value={text}
      maxlength={MESSAGE}
      disabled={lost}
      aria-label={t('room.chat.write')}
      placeholder={t('room.chat.write')}
      autocomplete="off"
      onkeydown={(e) => {
        if (e.key !== 'Escape') return
        e.preventDefault()
        box.blur()
      }}
    />
    <button aria-label={t('room.chat.send')} title={t('room.chat.send')} disabled={lost || !text.trim()}
      ><SendHorizontal size={19} /></button
    >
  </form>
</section>

<style>
  .chat {
    position: sticky;
    top: 0;
    grid-area: 1 / 2 / span 2;
    display: flex;
    flex-direction: column;
    /* The page scrolls beside it. */
    height: calc(100dvh - var(--top) - 0.36rem - var(--pad));
    min-height: 16rem;
    padding: 0.4rem 0.9rem 0.9rem;
    border-radius: 1.06rem;
    background: color-mix(in srgb, var(--control) 62%, transparent);
  }
  ol {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 0.95rem;
    min-height: 0;
    margin: 0;
    padding: 0.8rem 0.2rem 1rem;
    overflow: auto;
    list-style: none;
    scrollbar-width: thin;
    scrollbar-color: var(--line) transparent;
    border-radius: 0.5rem;
  }
  ol > :global(:first-child) {
    margin-top: auto;
  }
  ol:focus-visible {
    outline-offset: -2px;
  }
  .happened,
  .nobody {
    color: var(--muted);
    font-size: 0.9rem;
    text-align: center;
    text-wrap: balance;
    overflow-wrap: anywhere;
  }
  .nobody {
    margin-block: auto;
  }
  .reacted {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 0.4rem;
  }
  .reacted span {
    padding: 0.18rem 0.7rem;
    border-radius: 1rem;
    background: var(--hover);
    color: var(--secondary);
    font-size: 0.88rem;
  }
  .reacted b {
    margin-left: 0.35rem;
  }
  .said {
    display: flex;
    gap: 0.6rem;
    max-width: 94%;
  }
  .said div {
    min-width: 0;
  }
  .said small {
    display: flex;
    align-items: baseline;
    gap: 0.5rem;
    margin-bottom: 0.2rem;
    font-size: 0.86rem;
  }
  .said b {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: color-mix(in oklab, var(--tone) 62%, var(--fg));
  }
  time {
    flex: none;
    font-size: 0.78rem;
  }
  .said p {
    width: fit-content;
    padding: 0.42rem 0.8rem;
    border-radius: 0.95rem;
    background: var(--hover);
    color: var(--fg);
    line-height: 1.4;
    overflow-wrap: anywhere;
    user-select: text;
  }
  .said p + p {
    margin-top: 0.22rem;
  }
  .own {
    align-self: end;
  }
  .own small {
    justify-content: end;
  }
  .own p {
    margin-left: auto;
    background: color-mix(in srgb, var(--tone) 26%, var(--panel));
  }
  .latest {
    align-self: center;
    min-height: 2.1rem;
    margin: -2.6rem 0 0.5rem;
    padding: 0 0.9rem;
    border-radius: 2rem;
    background: var(--fg);
    color: var(--bg);
    font-size: 0.88rem;
    z-index: 1;
  }
  .latest:hover {
    background: var(--secondary);
    color: var(--bg);
  }
  .reactions {
    display: flex;
    justify-content: space-between;
    padding: 0.2rem 0.2rem 0.55rem;
  }
  .reactions button {
    width: 2.35rem;
    height: 2.35rem;
    font-size: 1.4rem;
    line-height: 1;
  }
  .reactions button:hover:enabled {
    background: var(--hover);
  }
  .finder {
    flex: none;
    padding-right: 0.8rem;
    background: var(--panel);
  }
  .finder input {
    user-select: text;
  }
  .finder button:enabled {
    color: var(--accent);
  }
  @media (max-width: 900px) {
    .chat {
      position: static;
      grid-area: auto;
      margin-top: 1.2rem;
      height: min(26rem, 85dvh - var(--top));
    }
  }
  @media (prefers-reduced-motion: no-preference) {
    .reactions button {
      transition: transform 0.12s;
    }
    .reactions button:hover:enabled {
      transform: scale(1.14);
    }
  }
</style>
