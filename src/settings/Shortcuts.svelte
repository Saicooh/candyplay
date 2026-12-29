<script lang="ts">
  import { Search, SearchX, X } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { keyCaps, keyName, shortcuts, type Shortcut } from '../lib/shortcuts'
  import { key as normalize } from '../lib/titles'
  import { preferences } from '../state/preferences.svelte'
  const titles = {
    library: t('settings.sections.library'),
    playback: t('settings.sections.playback'),
    scenes: t('settings.shortcuts.scenes'),
    picture: t('settings.shortcuts.picture'),
    extra: t('settings.shortcuts.extra'),
  }
  type Group = keyof typeof titles
  let { editing = $bindable() }: { editing: string } = $props()
  let prefs = $derived(preferences.draft!)
  let filter = $state('')
  let clash = $derived.by<{ key: string; other: Shortcut } | undefined>(() => {
    void editing
    return undefined
  })
  function group(s: Shortcut): Group {
    if (s.where === 'library') return 'library'
    if (['intro', 'marks', 'phrase', 'again', 'tracks'].includes(s.id)) return 'scenes'
    if (['smooth', 'compare', 'scale', 'full', 'float', 'shot', 'defect'].includes(s.id))
      return 'picture'
    if (['time', 'hide', 'diagnosis', 'help', 'quit'].includes(s.id)) return 'extra'
    return 'playback'
  }
  const label = (s: Shortcut) =>
    s.id === 'back' || s.id === 'forward' ? t(`settings.shortcuts.${s.id}`, { n: prefs.seek }) : s.name
  let groups = $derived.by(() => {
    const q = normalize(filter) || filter.trim()
    const result = new Map<Group, Shortcut[]>()
    for (const s of shortcuts) {
      const id = group(s)
      const keys = keyCaps(prefs.keys[s.id]).join(' + ')
      if (
        q &&
        !keys.includes(q) &&
        ![s.name, titles[id], s.where === 'video' ? t('settings.shortcuts.video') : '', keys].some(
          (term) => normalize(term).includes(q),
        )
      )
        continue
      if (!result.has(id)) result.set(id, [])
      result.get(id)!.push(s)
    }
    return [...result]
  })
  // Fill the shorter column first.
  let columns = $derived.by(() => {
    const sides: (typeof groups)[] = [[], []]
    const height = (side: typeof groups) => side.reduce((n, [, listed]) => n + listed.length + 1, 0)
    for (const entry of groups) sides[height(sides[0]) <= height(sides[1]) ? 0 : 1].push(entry)
    return sides
  })
  function assign(id: string, key: string) {
    const where = shortcuts.find((s) => s.id === id)!.where
    const other = shortcuts.find((s) => s.id !== id && s.where === where && prefs.keys[s.id] === key)
    if (other && !clash) {
      clash = { key, other }
      return
    }
    if (other) prefs.keys[other.id] = ''
    prefs.keys[id] = key
    editing = ''
    clash = undefined
  }
  function capture(e: KeyboardEvent) {
    if (!editing) return
    e.stopPropagation()
    if (e.key === 'Escape') {
      e.preventDefault()
      editing = ''
      return
    }
    if (clash) return
    // Keep Tab and Enter available for keyboard navigation.
    if (e.key === 'Tab' || e.key === 'Enter') return
    e.preventDefault()
    const key = keyName(e)
    if (key) assign(editing, key)
  }
</script>

<svelte:window onkeydowncapture={capture} />
<div class="heading keys-title">
  <h1>{t('settings.sections.shortcuts')}</h1>
  <small>{t('settings.shortcuts.hint')}</small>
  <div class="finder">
    <Search size={18} /><input
      aria-label={t('settings.shortcuts.search')}
      placeholder={t('settings.shortcuts.searchHint')}
      onkeydown={(event) => {
        if (event.key === 'Escape' && filter) {
          event.preventDefault()
          filter = ''
        }
      }}
      onfocus={() => (editing = '')}
      bind:value={filter}
    />
    {#if filter}<button
        class="icon"
        aria-label={t('settings.shortcuts.clear')}
        onclick={() => (filter = '')}><X size={16} /></button
      >{/if}
  </div>
</div>
{#if groups.length}
  <div class="keys-columns">
    {#each columns as side}
      <div>
        {#each side as [id, listed] (id)}
          <h2 class="keys-group">{titles[id]}<small>{listed.length}</small></h2>
          <div class="keys" role="table" aria-label={titles[id]}>
            {#each listed as s (s.id)}
              <div role="row" class={[{ editing: editing === s.id }]}>
                <span role="cell">{label(s)}</span>
                <span role="cell" class="caps">
                  {#if editing === s.id && clash}
                    <em>
                      {t('settings.shortcuts.clash', {
                        keys: keyCaps(clash.key).join(' + '),
                        name: clash.other.name,
                      })}
                    </em>
                    <button class="btn" onclick={() => assign(s.id, clash!.key)}>
                      {t('settings.shortcuts.replace')}
                    </button>
                  {/if}
                  <button
                    class="combo"
                    title={editing === s.id
                      ? t('common.cancel')
                      : t('settings.shortcuts.change', { name: s.name })}
                    aria-label={editing === s.id
                      ? t('common.cancel')
                      : t('settings.shortcuts.change', { name: s.name }) +
                        ': ' +
                        (keyCaps(prefs.keys[s.id]).join(' + ') || t('settings.shortcuts.none'))}
                    onclick={() => {
                      editing = editing === s.id ? '' : s.id
                      clash = undefined
                    }}
                  >
                    {#if editing === s.id}
                      {#if !clash}<em>{t('settings.shortcuts.press')}</em>{/if}<X size={17} />
                    {:else}
                      {#each keyCaps(prefs.keys[s.id]) as cap, i}{#if i}<i>+</i>{/if}<kbd>{cap}</kbd
                        >{:else}<em>{t('settings.shortcuts.none')}</em>{/each}
                    {/if}
                  </button>
                </span>
              </div>
            {/each}
          </div>
        {/each}
      </div>
    {/each}
  </div>
{:else}
  <div class="empty">
    <SearchX />
    <h2>{t('settings.shortcuts.noMatch', { query: filter })}</h2>
    <button class="btn" onclick={() => (filter = '')}>{t('settings.shortcuts.showAll')}</button>
  </div>
{/if}
