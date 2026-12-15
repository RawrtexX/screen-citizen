<script lang="ts">
  // Lädt eine selten gebrauchte Ansicht (Dialoge, Editor) erst bei Bedarf nach.
  // Das hält den ersten Start des Panels klein; `lazy.ts` lädt sie danach im Leerlauf vor.
  import type { Component } from 'svelte';

  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  let { load, ...rest }: { load: () => Promise<{ default: Component<any> }>; [key: string]: unknown } = $props();
</script>

{#await load() then m}
  <m.default {...rest} />
{/await}
