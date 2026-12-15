<script lang="ts">
  // Logo: Glas-Bildschirm mit Knopf-Raster, ein Knopf leuchtet in der MFD-Farbe, dazu eine Umlaufbahn.
  let { size = 32 }: { size?: number } = $props();
</script>

<svg viewBox="0 0 64 64" width={size} height={size} aria-hidden="true">
  <rect x="7" y="11" width="50" height="42" rx="12" fill="#1a1f25" stroke="#ffffff" stroke-opacity=".16" stroke-width="1" />
  <rect class="lit" x="13" y="17" width="17" height="13" rx="4.5" />
  <rect x="34" y="17" width="17" height="13" rx="4.5" fill="#ffffff" fill-opacity=".13" />
  <rect x="13" y="34" width="17" height="13" rx="4.5" fill="#ffffff" fill-opacity=".13" />
  <rect x="34" y="34" width="17" height="13" rx="4.5" fill="#ffffff" fill-opacity=".13" />
  <path d="M4.5 42 C 13 59.5, 49 61, 57.5 24" fill="none" stroke="var(--text, #e7eff8)" stroke-opacity=".7" stroke-width="2.4" stroke-linecap="round" />
  <circle cx="57.5" cy="24" r="2.8" fill="var(--text, #e7eff8)" />
</svg>

<style>
  .lit {
    fill: var(--accent, #4aa8ff);
    filter: drop-shadow(0 0 2px var(--accent, #4aa8ff));
    transition: fill 600ms;
  }
</style>
