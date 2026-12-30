<script lang="ts">
  import { untrack } from 'svelte'
  import { t } from '../lib/i18n'
  import { cleanName, NAME, serverName } from '../lib/rooms'
  import { preferences } from '../state/preferences.svelte'
  import { room } from '../state/room.svelte'
  import { colorNames } from '../together/choices'
  import Seen from '../together/Seen.svelte'
  import Swatches from './Swatches.svelte'

  let prefs = $derived(preferences.draft!)
  // svelte-ignore state_referenced_locally
  let name = $state(prefs.roomName)
  // svelte-ignore state_referenced_locally
  let server = $state(prefs.roomServer)
  // The fields keep what is being typed. They only change when the setting does, as when it is restored.
  $effect(() => {
    if (cleanName(untrack(() => name)) !== prefs.roomName) name = prefs.roomName
  })
  $effect(() => {
    if ((serverName(untrack(() => server)) ?? '') !== prefs.roomServer) server = prefs.roomServer
  })
  let wrong = $derived(!!server.trim() && !serverName(server))
  let color = $derived(prefs.roomColor || room.color)
</script>

<section class="settings-more">
  <h2>{t('places.together')}</h2>
  <div class="mine">
    <div>
      <label class="line">
        {t('room.lobby.name')}
        <input
          class="text"
          maxlength={NAME}
          autocomplete="off"
          spellcheck="false"
          placeholder={t('room.lobby.placeholder')}
          bind:value={name}
          oninput={() => (prefs.roomName = cleanName(name))}
        />
      </label>
      <Swatches
        label={t('room.lobby.color')}
        options={colorNames()}
        bind:value={() => color, (color) => (prefs.roomColor = color)}
      />
      <label class="line">
        <span
          >{t('room.server.title')}<small class={{ wrong }} role="status"
            >{wrong
              ? t('room.server.wrong')
              : t(room.usual === null ? 'room.server.needed' : 'room.server.note')}</small
          ></span
        >
        <input
          class="text"
          autocomplete="off"
          spellcheck="false"
          autocapitalize="off"
          placeholder={room.usual ? t('room.server.usual') : 'rooms.example.org'}
          aria-invalid={wrong}
          bind:value={server}
          oninput={() => {
            // Half an address must not replace the one that works.
            const name = serverName(server)
            if (name || !server.trim()) prefs.roomServer = name ?? ''
          }}
        />
      </label>
    </div>
    <figure>
      <figcaption>{t('room.lobby.seen')}</figcaption>
      <Seen who={{ name, color }} />
    </figure>
  </div>
</section>

<style>
  .mine {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(16rem, 23rem);
    gap: clamp(1.5rem, 4cqw, 4rem);
    align-items: center;
  }
  label,
  .mine :global(.field) {
    min-height: 4.1rem;
    margin: 0;
    padding-block: 0.52rem;
    border-bottom: 1px solid var(--line);
    font-weight: 600;
  }
  label:last-child {
    border: 0;
  }
  .text {
    width: min(19rem, 50%);
    height: 2.7rem;
    padding: 0 0.9rem;
    border: 1px solid var(--line);
    border-radius: 0.55rem;
    background: var(--control);
    font-weight: 400;
    user-select: text;
  }
  .text:focus-visible {
    outline: 0;
    border-color: var(--accent);
  }
  .text[aria-invalid='true'] {
    border-color: var(--alert);
  }
  .wrong {
    color: var(--alert);
  }
  figure {
    display: grid;
    gap: 0.8rem;
    margin: 0;
    padding: 1.2rem 1.3rem 1.4rem;
    border-radius: 0.9rem;
    background: linear-gradient(120deg, #26304a, #57466f);
  }
  figcaption {
    color: #ececf1;
    font-size: 0.88rem;
  }
  @container prefs (max-width: 48rem) {
    .mine {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
