<script lang="ts">
  import { CirclePlay } from '@lucide/svelte'
  import { version } from '../../package.json'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import ResourceLink from './ResourceLink.svelte'
  import Updates from './Updates.svelte'
</script>

<div class="settings-layout even">
  <section>
    <div class="about-brand">
      <img src="/candy.svg" width="66" alt="" />
      <div>candyplay<small>{version}</small></div>
    </div>
    <Updates />
    <ResourceLink target="release" title={t('settings.about.release')} />
  </section>
  <section>
    <h2>{t('settings.about.help')}</h2>
    <button class="btn" onclick={() => dialogs.show('guide')}><CirclePlay />{t('guide.open')}</button>
    <hr />
    <h2>{t('settings.about.credits')}</h2>
    <p>{t('settings.about.author')} · GPL-3.0</p>
    <p>{t('settings.about.tech')}</p>
    <div class="links">
      <ResourceLink target="project" title={t('settings.about.project')} />
      <ResourceLink target="licenses" title={t('settings.about.licenses')} />
    </div>
  </section>
</div>

<style>
  .about-brand {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    font:
      600 2.6rem Fredoka,
      sans-serif;
    letter-spacing: -0.04em;
  }
  .about-brand small {
    font:
      600 1rem 'Segoe UI',
      sans-serif;
    color: var(--secondary);
    display: block;
    letter-spacing: normal;
    user-select: text;
  }
  .links {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    margin-top: 0.6rem;
  }
  p {
    line-height: 1.6;
    color: var(--secondary);
    margin-top: 0.4rem;
  }
  button {
    margin-top: 0.5rem;
  }
</style>
