<script lang="ts">
  // Logo: dunkler Bildschirm mit Knopf-Raster, ein Knopf leuchtet in der MFD-Farbe, dazu eine Umlaufbahn.
  let { size = 32 }: { size?: number } = $props();
</script>

<svg viewBox="0 0 64 64" width={size} height={size} aria-hidden="true">
  <g transform="translate(32 32) scale(1.15) translate(-32.8 -36)">
    <rect x="13" y="14" width="38" height="34" rx="8" fill="#17191c" />
    <rect class="lit" x="18" y="19" width="12.5" height="10.5" rx="3" />
    <rect x="33.5" y="19" width="12.5" height="10.5" rx="3" fill="#fff" fill-opacity=".09" />
    <rect x="18" y="32.5" width="12.5" height="10.5" rx="3" fill="#fff" fill-opacity=".09" />
    <rect x="33.5" y="32.5" width="12.5" height="10.5" rx="3" fill="#fff" fill-opacity=".09" />
    <path class="orbit" d="M8 41 C 15 57, 47 58, 55.5 25" fill="none" stroke-width="1.8" stroke-linecap="round" />
    <circle class="moon" cx="55.5" cy="25" r="2.2" />
  </g>
</svg>

<style>
  .lit {
    fill: var(--accent, #ff9a2e);
    transition: fill 600ms;
  }
  .orbit {
    stroke: var(--accent, #ff9a2e);
    stroke-opacity: 0.7;
    transition: stroke 600ms;
  }
  .moon {
    fill: color-mix(in srgb, var(--accent, #ff9a2e) 45%, white);
  }
</style>
