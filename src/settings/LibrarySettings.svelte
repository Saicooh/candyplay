<script lang="ts">
  import { ChevronDown, Images, ScanSearch, ShieldCheck } from '@lucide/svelte'
  import { artwork } from '../state/artwork.svelte'
  import { native } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import TmdbToken from './TmdbToken.svelte'
  import Toggle from './Toggle.svelte'
</script>

<div class="settings-layout even">
  <section>
    <h2>Fichas e imágenes</h2>
    <Toggle
      name="metadata"
      title="Buscar fichas automáticamente"
      note="Consulta en línea el título de cada serie."
    />
    {#if artwork.issue}<p role="status">{artwork.issue}</p>
    {:else if artwork.remaining}<p role="status">Fichas pendientes · {artwork.remaining}</p>{/if}
    <details class="fold">
      <summary><ScanSearch />Corregir una ficha<ChevronDown /></summary>
      <p>
        Abre la serie y elige <b>··· → Ficha e imágenes</b>. Busca otro título o selecciona
        <b>Solo archivos locales</b>.
      </p>
    </details>
    <details class="fold">
      <summary><Images />Usar imágenes propias<ChevronDown /></summary>
      <p>
        Guarda <b>poster.jpg</b>, <b>banner.jpg</b> o <b>logo.png</b> junto a los vídeos. Tienen prioridad
        sobre las imágenes descargadas.
      </p>
    </details>
    <details class="fold">
      <summary><ShieldCheck />Privacidad y uso sin conexión<ChevronDown /></summary>
      <p>
        Los vídeos, las rutas y el historial se quedan en tu equipo. Las fichas descargadas siguen
        disponibles sin conexión.
      </p>
    </details>
  </section>
  <section>
    <h2>Proveedores</h2>
    <div class="provider">
      <div>
        <h3>AniList</h3>
        <small>Portadas, sinopsis y géneros.</small>
      </div>
      <small>Predeterminado</small>
    </div>
    <div class="provider">
      <div>
        <img src="/tmdb.svg" alt="TMDB" width="96" />
        <small>Puede añadir imágenes y sinopsis en español.</small>
      </div>
      {#if preferences.tokenDraft !== undefined}<small>Sin guardar</small>
      {:else if !artwork.tmdb}<small>Opcional</small>
      {:else if preferences.tokenSource === 'environment'}<small>Variable de entorno</small>
      {:else}<small class="configured">Token guardado</small>{/if}
    </div>
    {#if native}
      <TmdbToken />
    {:else}
      <p>Configura TMDB en la aplicación de Windows.</p>
    {/if}
    <small class="credit" lang="en"
      >This product uses the TMDB API but is not endorsed or certified by TMDB.</small
    >
  </section>
</div>

<style>
  .provider {
    display: flex;
    align-items: baseline;
    gap: 1rem;
    justify-content: space-between;
    padding-block: 0.85rem;
    min-height: clamp(4.1rem, 7.6vh, 5rem);
  }
  .provider + .provider {
    border-top: 1px solid var(--line);
  }
  .provider > small {
    flex: none;
    font-size: 0.87rem;
  }
  .configured {
    color: var(--info);
  }
  .provider div small {
    display: block;
    margin-top: 0.32rem;
  }
  .credit {
    display: block;
    font-size: 0.83rem;
    line-height: 1.5;
  }
  p {
    line-height: 1.55;
    color: var(--secondary);
    margin: 0.6rem 0 1rem;
  }
  b {
    font-weight: 600;
    color: var(--fg);
  }
</style>
