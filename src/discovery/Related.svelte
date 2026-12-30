<script lang="ts">
  import { Library } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { discovery } from './state.svelte'
  import { nameOf, type Detail, type Related } from './anime'

  let { detail }: { detail: Detail } = $props()
  let rows = $derived.by(() => {
    const used = new Set([detail.id])
    const valid = (a?: Related | null): a is Related =>
      !!a && a.type === 'ANIME' && discovery.visible(a) && !used.has(a.id)
    const prequels: Related[] = []
    const sequels: Related[] = []
    const related: Related[] = []
    const recommended: Related[] = []
    for (const edge of detail.relations?.edges ?? []) {
      if (!edge || !valid(edge.node)) continue
      used.add(edge.node.id)
      if (edge.relationType === 'PREQUEL') prequels.push(edge.node)
      else if (edge.relationType === 'SEQUEL') sequels.push(edge.node)
      else if (['SIDE_STORY', 'PARENT', 'ALTERNATIVE', 'SPIN_OFF'].includes(edge.relationType))
        related.push(edge.node)
    }
    for (const node of detail.recommendations?.nodes ?? []) {
      const a = node?.mediaRecommendation
      if (!valid(a)) continue
      used.add(a.id)
      recommended.push(a)
    }
    sequels.sort((a, b) => Number(discovery.local.has(b.id)) - Number(discovery.local.has(a.id)))
    return { prequels, sequels, related, recommended }
  })
  const groups = ['prequels', 'sequels', 'related', 'recommended'] as const
</script>

{#each groups as group}
  {#if rows[group].length}
    <h3>{t(`lists.${group}`)}</h3>
    <div class="related">
      {#each rows[group].slice(0, 6) as card (card.id)}
        <button onclick={() => dialogs.show('anime', { anime: card })} title={nameOf(card)}>
          {#if card.coverImage.extraLarge}<img
              loading="lazy"
              alt=""
              src={card.coverImage.extraLarge}
              referrerpolicy="no-referrer"
            />{/if}
          <span
            >{nameOf(card)}
            {#if discovery.local.has(card.id)}<small><Library size={14} />{t('lists.inLibrary')}</small
              >{/if}
          </span>
        </button>
      {/each}
    </div>
  {/if}
{/each}

<style>
  h3 {
    margin: 1.55rem 0 0.85rem;
  }
  .related {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(17rem, 100%), 1fr));
    gap: 0.75rem 1.25rem;
  }
  button {
    justify-content: start;
    text-align: left;
    gap: 0.9rem;
    background: var(--control);
    overflow: hidden;
    padding-right: 0.6rem;
  }
  button:hover {
    background: var(--hover);
  }
  span {
    padding-block: 0.6rem;
    overflow-wrap: anywhere;
    font-weight: 600;
  }
  span:first-child {
    padding-left: 0.75rem;
  }
  img {
    width: 3.8rem;
    aspect-ratio: 0.72;
    object-fit: cover;
    align-self: stretch;
  }
  small {
    display: flex;
    gap: 0.35rem;
    align-items: center;
    color: var(--info);
    margin-top: 0.25rem;
  }
</style>
