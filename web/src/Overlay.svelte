<script lang="ts">
  // Stream-Overlay für OBS (Browser-Quelle): Schiff, Statistik und Ereignisse, durchsichtiger
  // Hintergrund. Verbindet sich mit dem Nur-Lese-Schlüssel und kann keine Tasten auslösen.
  import { Connection, type ConnectionState } from './lib/api';
  import LogWidget from './lib/LogWidget.svelte';
  import { t } from './lib/i18n.svelte';
  import type { GameState } from './lib/types';

  let { token }: { token: string } = $props();
  let game = $state<GameState | null>(null);
  let conn = $state<ConnectionState>('connecting');
  let failures = $state(0);

  $effect(() => {
    const c = new Connection(
      token,
      (s) => {
        conn = s;
        if (s === 'offline') failures++;
        if (s === 'online') failures = 0;
      },
      () => {},
      (g) => (game = g),
    );
    return () => c.close();
  });
</script>

<div class="overlay">
  {#if game}
    <LogWidget {game} compact />
  {:else if failures > 3}
    <p class="wait">{t('overlayNoAccess')}</p>
  {:else}
    <p class="wait">{conn === 'online' ? '' : t('overlayWaiting')}</p>
  {/if}
</div>

<style>
  :global(html.overlay),
  :global(html.overlay body) {
    background: transparent !important;
  }
  .overlay {
    padding: 12px;
    max-width: 460px;
    /* Lesbar auf jedem Spielbild */
    filter: drop-shadow(0 2px 6px rgb(0 0 0 / 0.6));
  }
  .wait {
    color: var(--label-2);
    font-size: 0.85rem;
  }
</style>
