<script lang="ts">
  import { TOKEN_KEY, type Api } from './api';
  import type { Info } from './types';

  let { api, info, onclose }: { api: Api; info: Info | null; onclose: () => void } = $props();

  let confirmRotate = $state(false);
  let rotateError = $state<string | null>(null);
  const secure = location.protocol === 'https:' || location.hostname === '127.0.0.1' || location.hostname === 'localhost';

  async function rotate() {
    try {
      const token = await api.rotateToken();
      localStorage.setItem(TOKEN_KEY, token);
      location.reload();
    } catch (e) {
      rotateError = String(e);
    }
  }
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label="Gerät verbinden" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <h2>Tablet oder Handy verbinden</h2>
    {#if info?.lanUrl}
      <p>Gerät ins selbe WLAN wie den PC bringen und den Code mit der Kamera scannen.</p>
      <img src={api.qrUrl()} alt="QR-Code zum Verbinden" width="240" height="240" />
      <code>{info.lanUrl.replace(/token=.*/, 'token=…')}</code>
      <div class="sec">
        <strong>🔒 Verschlüsselt (TLS 1.3)</strong>
        <p>
          Beim ersten Öffnen warnt der Browser („Verbindung nicht privat“), weil das Zertifikat von
          diesem PC selbst erstellt wurde. Das ist hier erwartet. Zur Kontrolle muss der
          Fingerabdruck in den Zertifikatsdetails des Browsers genau so lauten:
        </p>
        {#if info.tlsFingerprint}<code class="fp">{info.tlsFingerprint}</code>{/if}
      </div>
      <p class="hint">Tipp: Im Browser „Zum Startbildschirm hinzufügen“ wählen, dann startet das Panel wie eine App.</p>
    {:else}
      <p>Der Server läuft nur für diesen PC (Option <code>--localhost-only</code>).</p>
    {/if}
    {#if !secure}
      <p class="warn">Diese Verbindung ist nicht verschlüsselt.</p>
    {/if}

    <div class="rotate">
      {#if !confirmRotate}
        <button onclick={() => (confirmRotate = true)}>Neuen Zugangsschlüssel erzeugen</button>
      {:else}
        <p>Alle anderen Geräte verlieren den Zugang und müssen den QR-Code neu scannen.</p>
        <button class="danger" onclick={rotate}>Ja, neuen Schlüssel erzeugen</button>
        <button onclick={() => (confirmRotate = false)}>Abbrechen</button>
      {/if}
      {#if rotateError}<p class="warn">{rotateError}</p>{/if}
    </div>

    {#if info}
      <p class="hint">Layouts: <code class="inline">{info.layoutsDir}</code> · Eingabe: {info.backend} · v{info.version}</p>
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
    overflow-y: auto;
  }
  .dialog {
    background: var(--surface);
    border: 1px solid var(--accent);
    border-radius: var(--radius);
    padding: 20px 24px;
    max-width: min(520px, 92vw);
    text-align: center;
    margin: 20px 0;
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
  code.inline {
    display: inline;
  }
  code.fp {
    font-size: 0.72rem;
    letter-spacing: 0.02em;
  }
  .sec {
    border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
    border-radius: var(--radius);
    padding: 8px 12px;
    font-size: 0.85rem;
    text-align: left;
  }
  .sec p {
    margin: 6px 0;
  }
  .hint {
    font-size: 0.8rem;
    opacity: 0.7;
  }
  .warn {
    color: #ff8a80;
    font-size: 0.85rem;
  }
  .rotate {
    margin: 12px 0;
    font-size: 0.85rem;
  }
  button {
    padding: 10px 18px;
    border-radius: var(--radius);
    border: 1px solid var(--accent);
    background: transparent;
    margin: 4px;
  }
  .danger {
    border-color: #ff5b5b;
    color: #ff8a80;
  }
</style>
