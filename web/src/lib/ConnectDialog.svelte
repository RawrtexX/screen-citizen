<script lang="ts">
  import type { Api } from './api';
  import type { Info } from './types';

  let { api, info, onclose }: { api: Api; info: Info | null; onclose: () => void } = $props();
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label="Gerät verbinden" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <h2>Tablet oder Handy verbinden</h2>
    {#if info?.lanUrl}
      <p>Gerät ins selbe WLAN wie den PC bringen und den Code mit der Kamera scannen.</p>
      <img src={api.qrUrl()} alt="QR-Code zum Verbinden" width="240" height="240" />
      <code>{info.lanUrl}</code>
      <p class="hint">Tipp: Im Browser „Zum Startbildschirm hinzufügen“ wählen, dann startet das Panel wie eine App.</p>
    {:else}
      <p>Der Server läuft nur für diesen PC (Option <code>--localhost-only</code>).</p>
    {/if}
    {#if info}
      <p class="hint">Layouts liegen in <code>{info.layoutsDir}</code> · Eingabe: {info.backend} · v{info.version}</p>
    {/if}
    <button class="close" onclick={onclose}>Schließen</button>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.65);
    display: grid;
    place-items: center;
    z-index: 10;
  }
  .dialog {
    background: var(--surface);
    border: 1px solid var(--accent);
    border-radius: var(--radius);
    padding: 20px 24px;
    max-width: min(460px, 92vw);
    text-align: center;
  }
  h2 {
    margin-top: 0;
    font-size: 1.2rem;
  }
  img {
    background: white;
    border-radius: 6px;
  }
  code {
    display: block;
    word-break: break-all;
    font-size: 0.8rem;
    opacity: 0.8;
    margin: 8px 0;
  }
  .hint {
    font-size: 0.8rem;
    opacity: 0.7;
  }
  .close {
    margin-top: 8px;
    padding: 10px 22px;
    border-radius: var(--radius);
    border: 1px solid var(--accent);
    background: transparent;
  }
</style>
