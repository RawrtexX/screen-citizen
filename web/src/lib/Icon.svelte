<script lang="ts">
  // Eigene, schlichte Symbole für die Power-Komponenten.
  let { name, size = 28 }: { name: string; size?: number } = $props();
</script>

<svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  {#if name === 'weapons'}
    <circle cx="12" cy="12" r="7" /><circle cx="12" cy="12" r="2" /><path d="M12 2v4M12 18v4M2 12h4M18 12h4" />
  {:else if name === 'shields'}
    <path d="M12 3l7 3v6c0 4.2-3 7.3-7 9-4-1.7-7-4.8-7-9V6z" /><path d="M12 7v10" />
  {:else if name === 'thrusters'}
    <path d="M12 3c3 4 5 6.5 5 10a5 5 0 0 1-10 0c0-2 .8-3.3 2-4.5 0 2 1 3 2 3 0-3-1-5.5 1-8.5z" />
  {:else if name === 'quantum'}
    <circle cx="12" cy="12" r="2.5" /><ellipse cx="12" cy="12" rx="9" ry="4" /><ellipse cx="12" cy="12" rx="9" ry="4" transform="rotate(60 12 12)" /><ellipse cx="12" cy="12" rx="9" ry="4" transform="rotate(-60 12 12)" />
  {:else if name === 'coolers'}
    <path d="M12 2v20M3.3 7l17.4 10M3.3 17L20.7 7" /><path d="M9 4l3 2 3-2M9 20l3-2 3 2" />
  {:else if name === 'lifesupport'}
    <path d="M12 20s-7-4.5-7-10a4 4 0 0 1 7-2.5A4 4 0 0 1 19 10c0 5.5-7 10-7 10z" /><path d="M8 12h2l1-2 2 4 1-2h2" />
  {:else if name === 'radar'}
    <circle cx="12" cy="12" r="1.5" /><path d="M12 12l6-6" /><path d="M5.6 18.4a9 9 0 1 1 12.8 0" /><path d="M8.5 15.5a5 5 0 1 1 7 0" />
  {:else if name === 'tractor'}
    <path d="M7 3v8a5 5 0 0 0 10 0V3" /><path d="M7 7h3M14 7h3" /><path d="M12 19v3M9 21l3 1 3-1" />
  {:else}
    <path d="M13 2L4 14h7l-1 8 9-12h-7z" />
  {/if}
</svg>
