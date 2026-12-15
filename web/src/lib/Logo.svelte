<script lang="ts">
  // Logo: dunkler Glas-Bildschirm mit Energie-Segmenten in der MFD-Farbe des Schiffs.
  let { size = 32 }: { size?: number } = $props();
</script>

<svg viewBox="0 0 64 64" width={size} height={size} aria-hidden="true">
  <rect x="5" y="7" width="54" height="50" rx="11" fill="#17191c" stroke="#ffffff" stroke-opacity=".12" />
  <rect x="14.60" y="46.40" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="14.60" y="40.85" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="14.60" y="35.30" width="6.8" height="4.1" rx="1" class="seg" opacity="0.14" />
  <rect x="14.60" y="29.75" width="6.8" height="4.1" rx="1" class="seg" opacity="0.14" />
  <rect x="14.60" y="24.20" width="6.8" height="4.1" rx="1" class="seg" opacity="0.14" />
  <rect x="14.60" y="18.65" width="6.8" height="4.1" rx="1" class="seg" opacity="0.14" />
  <rect x="24.20" y="46.40" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="24.20" y="40.85" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="24.20" y="35.30" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="24.20" y="29.75" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="24.20" y="24.20" width="6.8" height="4.1" rx="1" class="seg" opacity="0.14" />
  <rect x="24.20" y="18.65" width="6.8" height="4.1" rx="1" class="seg" opacity="0.14" />
  <rect x="33.80" y="46.40" width="6.8" height="4.1" rx="1" class="seg" opacity=".75" style="filter: blur(1.2px)" />
  <rect x="33.80" y="46.40" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="33.80" y="40.85" width="6.8" height="4.1" rx="1" class="seg" opacity=".75" style="filter: blur(1.2px)" />
  <rect x="33.80" y="40.85" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="33.80" y="35.30" width="6.8" height="4.1" rx="1" class="seg" opacity=".75" style="filter: blur(1.2px)" />
  <rect x="33.80" y="35.30" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="33.80" y="29.75" width="6.8" height="4.1" rx="1" class="seg" opacity=".75" style="filter: blur(1.2px)" />
  <rect x="33.80" y="29.75" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="33.80" y="24.20" width="6.8" height="4.1" rx="1" class="seg" opacity=".75" style="filter: blur(1.2px)" />
  <rect x="33.80" y="24.20" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="33.80" y="18.65" width="6.8" height="4.1" rx="1" class="seg" opacity=".75" style="filter: blur(1.2px)" />
  <rect x="33.80" y="18.65" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="43.40" y="46.40" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="43.40" y="40.85" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="43.40" y="35.30" width="6.8" height="4.1" rx="1" class="seg" opacity="1" />
  <rect x="43.40" y="29.75" width="6.8" height="4.1" rx="1" class="seg" opacity="0.14" />
  <rect x="43.40" y="24.20" width="6.8" height="4.1" rx="1" class="seg" opacity="0.14" />
  <rect x="43.40" y="18.65" width="6.8" height="4.1" rx="1" class="seg" opacity="0.14" />
</svg>

<style>
  .seg {
    fill: var(--accent, #ff9a2e);
    transition: fill 600ms;
  }
</style>
