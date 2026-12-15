<script lang="ts">
  // Symbol aus dem eigenen Set (glyphs.ts). Wächst mit der Schriftgröße.
  import { GLYPHS } from './glyphs';
  let { name, size = '1em' }: { name: string; size?: string | number } = $props();
</script>

<svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <!-- eslint-disable-next-line svelte/no-at-html-tags -->
  {@html GLYPHS[name] ?? ''}
</svg>
