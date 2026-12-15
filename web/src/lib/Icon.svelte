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
  {:else if name === 'fullscreen'}
    <path d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5" />
  {:else if name === 'fullscreen-exit'}
    <path d="M9 4v5H4M20 9h-5V4M15 20v-5h5M4 15h5v5" />
  {:else if name === 'edit'}
    <path d="M4 20h4L19 9l-4-4L4 16z" /><path d="M13.5 6.5l4 4" />
  {:else if name === 'reset'}
    <path d="M4 4v6h6" /><path d="M5.5 15a7 7 0 1 0 1.6-7.3L4 10" />
  {:else if name === 'keyboard'}
    <rect x="2.5" y="6" width="19" height="12" rx="2" /><path d="M6 10h.01M9.5 10h.01M13 10h.01M16.5 10h.01M6 14h.01M18 14h.01M9 14h6" />
  {:else if name === 'connect'}
    <rect x="6" y="2.5" width="12" height="19" rx="2.5" /><path d="M10.5 18.5h3" /><path d="M9 7h2v2H9zM13 7h2v2h-2zM9 11h2v2H9zM13 11h2v2h-2z" />
  {:else if name === 'phone'}
    <rect x="2.5" y="7" width="19" height="10.5" rx="2.5" /><path d="M18.5 12h.01" /><path d="M6 10.5h5M6 13.5h3" />
  {:else if name === 'tools'}
    <path d="M14.5 5.5a4 4 0 0 0-4.8 5.2L3.5 17l3.5 3.5 6.3-6.2a4 4 0 0 0 5.2-4.8l-2.5 2.5-2.4-.6-.6-2.4z" />
  {:else if name === 'menu'}
    <path d="M4 7h16M4 12h16M4 17h16" />
  {:else if name === 'help'}
    <circle cx="12" cy="12" r="9" /><path d="M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .9-1 1.6v.6" /><path d="M12 17h.01" />
  {:else if name === 'ship'}
    <path d="M12 2l3 7 6 4-6 1-3 8-3-8-6-1 6-4z" />
  {:else if name === 'timer'}
    <circle cx="12" cy="13" r="8" /><path d="M12 9v4l2.5 2.5" /><path d="M9 2h6" />
  {:else if name === 'notes'}
    <path d="M6 3h9l4 4v14H6z" /><path d="M14 3v5h5" /><path d="M9 12h7M9 16h5" />
  {:else if name === 'check'}
    <rect x="3.5" y="3.5" width="17" height="17" rx="3" /><path d="M8 12l3 3 5-6" />
  {:else if name === 'settings'}
    <circle cx="12" cy="12" r="3" /><path d="M12 2.5v2.2M12 19.3v2.2M4.6 4.6l1.6 1.6M17.8 17.8l1.6 1.6M2.5 12h2.2M19.3 12h2.2M4.6 19.4l1.6-1.6M17.8 6.2l1.6-1.6" /><circle cx="12" cy="12" r="6.5" />
  {:else if name === 'plus'}
    <path d="M12 5v14M5 12h14" />
  {:else if name === 'share'}
    <path d="M12 3v12" /><path d="M8 7l4-4 4 4" /><path d="M5 12v7a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-7" />
  {:else if name === 'close'}
    <path d="M6 6l12 12M18 6L6 18" />
  {:else}
    <path d="M13 2L4 14h7l-1 8 9-12h-7z" />
  {/if}
</svg>
