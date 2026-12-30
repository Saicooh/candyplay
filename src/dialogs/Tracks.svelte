<script lang="ts">
  import { Captions, Plus, Volume2 } from '@lucide/svelte'
  import LoadingRows from '../parts/LoadingRows.svelte'
  import { addSubtitle, applyTracks } from '../commands/episodes'
  import { t } from '../lib/i18n'
  import { chosen, pick, trackLabel, trackNote } from '../lib/tracks'
  import { dialogs } from '../state/dialogs.svelte'
  import { files } from '../state/files.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  let m = $derived(dialogs.media!)
  let choice = $derived(library.choiceOf(m))
  let prefs = $derived(preferences.saved)
  let tracks = $derived(files.of(m)?.tracks ?? [])
  let audio = $derived(tracks.filter((t) => t.type === 'audio'))
  let subs = $derived(tracks.filter((t) => t.type === 'sub'))
  let added = $state(false)
  let audioId = $derived(pick(tracks, 'audio', choice.audio, prefs.audio)?.id ?? 0)
  let subId = $derived(
    (added ? subs.filter((t) => t.external).at(-1)?.id : undefined) ??
      pick(tracks, 'sub', choice.sub, prefs.subs)?.id ??
      0,
  )
  let series = $state(true)
  function apply() {
    const a = audio.find((t) => t.id === audioId)
    const s = subs.find((t) => t.id === subId)
    applyTracks(
      m,
      { ...choice, ...(a ? { audio: chosen(a) } : {}), sub: s ? chosen(s) : { off: true } },
      series,
    )
  }
</script>

{#if files.reading === m.id}
  <p role="status">{t('dialogs.tracks.reading')}</p>
  <LoadingRows rows={5} columns={2} />
{:else if !tracks.length}
  <p>{t('dialogs.tracks.unread')}</p>
  <div class="actions end"><button class="btn" onclick={dialogs.close}>{t('common.close')}</button></div>
{:else}
  <div class="tracks reveal">
    <fieldset>
      <legend><Volume2 />{t('dialogs.tracks.audio')}</legend>
      {#each audio as track (track.id)}
        <label>
          <input type="radio" name="audio" value={track.id} bind:group={audioId} /><span>
            {trackLabel(track)}<small>{trackNote(track)}</small>
          </span>
        </label>
      {:else}<p>{t('dialogs.tracks.noAudio')}</p>{/each}
    </fieldset>
    <fieldset>
      <legend><Captions />{t('settings.sections.subtitles')}</legend>
      {#each subs as track (track.id)}
        <label>
          <input type="radio" name="sub" value={track.id} bind:group={subId} /><span title={track.title}>
            {trackLabel(track)}<small>{trackNote(track)}</small>
          </span>
        </label>
      {/each}
      <label>
        <input type="radio" name="sub" value={0} bind:group={subId} /><span
          >{t('dialogs.tracks.off')}</span
        >
      </label>
      <button
        class="add"
        onclick={() => {
          added = true
          addSubtitle(m)
        }}
      >
        <Plus />{t('dialogs.tracks.add')}
      </button>
    </fieldset>
  </div>
  <div class="actions end">
    <label class="check">
      <input type="checkbox" class="tick" bind:checked={series} />{t('dialogs.tracks.remember')}
    </label>
    <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
    <button class="btn primary" onclick={apply}>{t('dialogs.tracks.apply')}</button>
  </div>
{/if}
