<script lang="ts">
  import { Bug, CirclePlay, FileText, FolderGit2, Scale, Sparkles } from '@lucide/svelte'
  import { version } from '../../package.json'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { native } from '../state/native'
  import ResourceLink from './ResourceLink.svelte'
  import Updates from './Updates.svelte'
</script>

<div class="about-brand">
  <img src="/candy.svg" width="118" alt="" />
  <div>
    <strong>candyplay<small>{version}</small></strong>
    <p>{t('settings.about.tech')}</p>
    <p class="metadata">{t('settings.about.author')} <small>GPL-3.0</small></p>
  </div>
</div>
<div class="settings-layout even">
  <section>
    <Updates />
  </section>
  <section>
    <h2>{t('settings.about.help')}</h2>
    <div class="links">
      <button class="box resource" onclick={() => dialogs.show('guide')}>
        <CirclePlay />{t('guide.open')}
      </button>
      <button class="box resource" onclick={() => dialogs.show('news')}>
        <Sparkles />{t('news.open')}
      </button>
      <ResourceLink target="release" title={t('settings.about.release')} icon={FileText} />
      <ResourceLink target="project" title={t('settings.about.project')} icon={FolderGit2} />
      <ResourceLink target="licenses" title={t('settings.about.licenses')} icon={Scale} />
      {#if native}<button class="box resource" onclick={() => dialogs.show('report')}>
          <Bug />{t('settings.about.report')}
        </button>{/if}
    </div>
  </section>
</div>

<style>
  .about-brand {
    display: flex;
    align-items: center;
    gap: 2rem;
    margin-top: 1.65rem;
    min-height: clamp(9rem, 29vh, 18rem);
    padding: 1.6rem 2.8rem;
    border: 1px solid var(--line);
    border-radius: 1.1rem;
    background: radial-gradient(
      circle at 0 0,
      color-mix(in srgb, var(--pink) 26%, var(--panel)),
      var(--panel) 62%
    );
  }
  .about-brand img {
    flex: none;
    width: 7rem;
  }
  strong {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 0 0.9rem;
    font:
      600 3.6rem/1.1 Fredoka,
      sans-serif;
    letter-spacing: -0.04em;
  }
  strong small {
    font:
      600 1.1rem 'Segoe UI',
      sans-serif;
    color: var(--secondary);
    letter-spacing: normal;
    user-select: text;
  }
  p {
    line-height: 1.6;
    color: var(--secondary);
  }
  strong + p {
    margin-top: 0.6rem;
  }
  .links {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.75rem;
  }
  @media (max-width: 620px) {
    .about-brand {
      gap: 1.2rem;
      padding: 1.3rem;
    }
    .about-brand img {
      width: 4.2rem;
    }
    strong {
      font-size: 2.4rem;
    }
  }
</style>
