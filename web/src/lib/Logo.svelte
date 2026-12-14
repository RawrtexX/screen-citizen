<script lang="ts">
  // Logo: ein Bildschirm mit Knopf-Raster, ein Knopf leuchtet, dazu eine Umlaufbahn.
  let { size = 32 }: { size?: number } = $props();
</script>

<svg viewBox="0 0 64 64" width={size} height={size} aria-hidden="true">
  <rect x="8" y="12" width="48" height="40" rx="9" fill="none" stroke="var(--accent, #36c6f4)" stroke-width="4" />
  <rect x="16" y="20" width="13" height="10" rx="3" fill="var(--accent, #36c6f4)" />
  <rect x="35" y="20" width="13" height="10" rx="3" fill="none" stroke="var(--accent, #36c6f4)" stroke-width="2.5" opacity="0.6" />
  <rect x="16" y="34" width="13" height="10" rx="3" fill="none" stroke="var(--accent, #36c6f4)" stroke-width="2.5" opacity="0.6" />
  <rect x="35" y="34" width="13" height="10" rx="3" fill="none" stroke="var(--accent, #36c6f4)" stroke-width="2.5" opacity="0.6" />
  <path d="M4 40 C 14 60, 50 60, 60 24" fill="none" stroke="var(--text, #d7f2ff)" stroke-width="2.5" stroke-linecap="round" opacity="0.85" />
  <circle cx="60" cy="24" r="3.2" fill="var(--text, #d7f2ff)" />
</svg>
