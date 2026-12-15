<script lang="ts">
  // Logo: dunkler Glas-Bildschirm mit Energie-Segmenten in der MFD-Farbe des Schiffs.
  let { size = 32 }: { size?: number } = $props();
</script>

<svg viewBox="0 0 64 64" width={size} height={size} aria-hidden="true">
  <rect x="5" y="5" width="54" height="54" rx="11" fill="#17191c" />
  <rect x="14.45" y="45.31" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="14.45" y="39.14" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="14.45" y="32.96" width="7.33" height="4.24" rx="1" class="seg" opacity="0.13" />
  <rect x="14.45" y="26.79" width="7.33" height="4.24" rx="1" class="seg" opacity="0.13" />
  <rect x="14.45" y="20.62" width="7.33" height="4.24" rx="1" class="seg" opacity="0.13" />
  <rect x="14.45" y="14.45" width="7.33" height="4.24" rx="1" class="seg" opacity="0.13" />
  <rect x="23.71" y="45.31" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="23.71" y="39.14" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="23.71" y="32.96" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="23.71" y="26.79" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="23.71" y="20.62" width="7.33" height="4.24" rx="1" class="seg" opacity="0.13" />
  <rect x="23.71" y="14.45" width="7.33" height="4.24" rx="1" class="seg" opacity="0.13" />
  <rect x="32.96" y="45.31" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="32.96" y="39.14" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="32.96" y="32.96" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="32.96" y="26.79" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="32.96" y="20.62" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="32.96" y="14.45" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="42.22" y="45.31" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="42.22" y="39.14" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="42.22" y="32.96" width="7.33" height="4.24" rx="1" class="seg" opacity="1" />
  <rect x="42.22" y="26.79" width="7.33" height="4.24" rx="1" class="seg" opacity="0.13" />
  <rect x="42.22" y="20.62" width="7.33" height="4.24" rx="1" class="seg" opacity="0.13" />
  <rect x="42.22" y="14.45" width="7.33" height="4.24" rx="1" class="seg" opacity="0.13" />
</svg>

<style>
  .seg {
    fill: var(--accent, #ff9a2e);
    transition: fill 600ms;
  }
</style>
