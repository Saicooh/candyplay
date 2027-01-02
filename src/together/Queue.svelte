<script lang="ts">
  import {
    Check,
    ChevronDown,
    ChevronUp,
    GripVertical,
    ListVideo,
    Play,
    Plus,
    Undo2,
    Users,
    X,
  } from '@lucide/svelte'
  import { episodeTitle, tag } from '../lib/format'
  import { t } from '../lib/i18n'
  import { library } from '../state/library.svelte'
  import { room } from '../state/room.svelte'

  let {
    edit,
    queuing,
    toggle,
    finish,
  }: { edit: boolean; queuing: boolean; toggle: () => void; finish: () => void } = $props()

  let view = $derived(room.view!)
  let items = $derived(view.queue ?? [])
  let revision = $derived(view.revision ?? 0)
  let canPlay = $derived(view.can && view.status === 'in')
  let opened = $state(false)
  let showing = $derived(opened && !queuing)
  let list = $state<HTMLOListElement>()
  let drag = $state<{ id: number; revision: number; index: number; pointer: number }>()

  function play(id: number) {
    room.taking = true
    void room.send({ type: 'advance', id, revision, after: room.n ?? 0 })
    opened = false
    finish()
  }
  function choose() {
    opened = queuing
    toggle()
  }
  function move(id: number, index: number) {
    void room.send({ type: 'move', id, revision, index })
  }
  // Pointer capture also works when the desktop app handles file drops itself.
  function grab(event: PointerEvent, id: number, index: number) {
    if (!event.isPrimary || event.button !== 0) return
    ;(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId)
    drag = { id, revision, index, pointer: event.pointerId }
  }
  function shift(event: PointerEvent) {
    if (!list || !drag || drag.pointer !== event.pointerId) return
    const bounds = list.getBoundingClientRect()
    if (event.clientY < bounds.top + 20) list.scrollTop -= 14
    else if (event.clientY > bounds.bottom - 20) list.scrollTop += 14
    const target = document.elementFromPoint(event.clientX, event.clientY)?.closest('li')
    if (target?.parentElement === list) drag.index = Number(target.dataset.index)
  }
  function drop(event: PointerEvent) {
    if (!drag || drag.pointer !== event.pointerId) return
    if (edit && revision === drag.revision && items[drag.index]?.id !== drag.id)
      move(drag.id, drag.index)
    drag = undefined
  }
</script>

<section aria-label={t('room.queue.title')} class={{ queuing }}>
  <div class="toolbar">
    <button
      class="summary"
      aria-expanded={showing}
      onclick={() => {
        if (queuing) choose()
        else opened = !opened
      }}
    >
      <ListVideo />
      {t('room.queue.title')}
      <b aria-live="polite">{items.length}</b>
      {#if showing}<ChevronUp size={16} />{:else}<ChevronDown size={16} />{/if}
      {#if !showing && items.length}
        <span class="next">{tag(items[0].episode)} · {items[0].episode.title}</span>
      {/if}
    </button>
    {#if canPlay && view.undo != null && view.episode}
      <button
        class="undo"
        title={t('room.undo')}
        aria-label={t('room.undo')}
        onclick={() => room.send({ type: 'undo', media: view.episode!.n, action: view.undo! })}
      >
        <Undo2 size={18} /><span>{t('room.undo')}</span>
      </button>
    {/if}
    {#if edit && (library.visible.length || queuing)}
      <button class={['btn', { primary: queuing }]} onclick={choose}>
        {#if queuing}<Check size={18} />{t('room.queue.done')}
        {:else}<Plus size={18} />{t('room.queue.add')}{/if}
      </button>
    {/if}
  </div>
  {#if showing}
    <ol bind:this={list}>
      {#each items as item, index (item.id)}
        {const title = $derived(episodeTitle(item.episode))}
        {const count = $derived(view.people.filter((p) => view.availability?.[p.id]?.includes(item.id)).length)}
        <li
          data-index={index}
          class={{ moving:drag?.id === item.id, target:drag?.index === index && drag.id !== item.id }}
        >
          {#if edit && items.length > 1}
            <span
              class="handle"
              aria-hidden="true"
              title={t('room.queue.drag')}
              onpointerdown={(e) => grab(e, item.id, index)}
              onpointermove={shift}
              onpointerup={drop}
              onlostpointercapture={() => (drag = undefined)}><GripVertical size={18} /></span
            >
          {/if}
          <span class="index">{index + 1}</span>
          <div class="entry">
            <h3 title={item.episode.title}>{item.episode.title}</h3>
            <small>{tag(item.episode)} · {t('room.queue.by', { name: item.name })}</small>
          </div>
          <button
            class={['copies', {complete:count === view.people.length}]}
            popovertarget={'room-copies-' + item.id}
            aria-label={t('room.queue.copies', { n: count, total: view.people.length, title })}
          >
            <Users size={17} />
            {count}/{view.people.length}
            <ChevronDown size={14} />
          </button>
          <div class="popup" popover="auto" id={'room-copies-' + item.id}>
            <h3>{title}</h3>
            {#each view.people as person (person.id)}
              {const has = $derived(view.availability?.[person.id]?.includes(item.id))}
              <div class="person">
                <span>{person.name}</span>
                <small class={{complete:has, missing:has === false}}>
                  {t(
                    has
                      ? 'room.queue.available'
                      : has === false
                        ? 'room.queue.missing'
                        : 'room.queue.unknown',
                  )}
                </small>
              </div>
            {/each}
          </div>
          {#if edit}
            <button
              class="icon"
              disabled={!index}
              aria-label={t('dialogs.queue.up', { title })}
              onclick={() => move(item.id, index - 1)}><ChevronUp size={18} /></button
            >
            <button
              class="icon"
              disabled={index === items.length - 1}
              aria-label={t('dialogs.queue.down', { title })}
              onclick={() => move(item.id, index + 1)}><ChevronDown size={18} /></button
            >
            <button
              class="icon"
              aria-label={t('dialogs.queue.remove', { title })}
              onclick={() => room.send({ type: 'remove', id: item.id, revision })}
              ><X size={18} /></button
            >
          {/if}
          {#if canPlay}
            <button
              class="icon play"
              title={t('room.queue.play', { title })}
              aria-label={t('room.queue.play', { title })}
              onclick={() => play(item.id)}><Play size={17} fill="currentColor" /></button
            >
          {/if}
        </li>
      {:else}
        <li><p>{t('room.queue.empty')}</p></li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  section {
    margin-bottom: 1rem;
    flex: none;
    border-radius: 0.9rem;
    background: var(--panel);
    border: 1px solid var(--line);
  }
  .queuing {
    position: sticky;
    top: 0;
    z-index: 1;
  }
  .toolbar,
  li,
  .person {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
  .toolbar {
    padding: 0.45rem 0.6rem;
  }
  .summary {
    min-height: 2.4rem;
    justify-content: start;
    font-weight: 600;
    padding: 0 0.6rem;
    flex: 1;
    min-width: 0;
    white-space: nowrap;
  }
  .summary b {
    font-size: 0.9rem;
    background: var(--active);
    color: var(--accent);
    padding: 0.06rem 0.5rem;
    border-radius: 1rem;
  }
  .next,
  .entry > * {
    display: block;
    text-overflow: ellipsis;
    white-space: nowrap;
    overflow: hidden;
  }
  .next,
  small,
  .copies,
  .undo {
    font-size: 0.93rem;
    color: var(--secondary);
    font-weight: 400;
  }
  .toolbar .btn,
  .undo {
    min-height: 2.35rem;
    gap: 0.5rem;
    font-size: 0.95rem;
    padding: 0 0.85rem;
    font-weight: 600;
  }
  .undo:hover {
    color: var(--accent);
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0 0.8rem;
    max-height: min(24rem, 42vh);
    overflow: auto;
    scrollbar-width: thin;
  }
  li {
    border-top: 1px solid var(--line);
    padding: 0.55rem 0.3rem;
    gap: 0.3rem;
  }
  .handle {
    display: grid;
    place-content: center;
    width: 1.6rem;
    align-self: stretch;
    touch-action: none;
    cursor: grab;
    color: var(--secondary);
  }
  .moving {
    opacity: 0.55;
  }
  .target {
    background: var(--active);
  }
  .index {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    text-align: center;
    min-width: 1.5rem;
  }
  .entry {
    flex: 1;
    min-width: 0;
    padding-inline: 0.5rem;
  }
  .entry h3 {
    font-size: 1.03rem;
  }
  .play {
    background: var(--control);
    color: var(--fg);
    border-radius: 50%;
  }
  .copies {
    gap: 0.45rem;
    padding-inline: 0.6rem;
    height: 2.35rem;
    font-variant-numeric: tabular-nums;
  }
  .complete {
    color: var(--info);
  }
  .missing {
    color: var(--alert);
  }
  .copies:hover,
  .play:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .popup {
    width: 22rem;
    padding: 0.9rem 1rem;
    color: var(--fg);
    inset: auto;
    margin: 0.4rem 0;
    position-area: bottom center;
    position-try-fallbacks:
      flip-block,
      bottom span-left,
      top span-left;
    max-height: min(23rem, calc(100% - 1rem));
    overflow-wrap: anywhere;
  }
  .popup h3 {
    padding-bottom: 0.5rem;
  }
  .person {
    border-top: 1px solid var(--line);
    padding: 0.5rem 0;
    justify-content: space-between;
  }
  .person small {
    white-space: nowrap;
  }
  @media (max-width: 900px) {
    .undo span {
      display: none;
    }
  }
</style>
