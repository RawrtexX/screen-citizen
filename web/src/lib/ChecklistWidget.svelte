<script lang="ts">
  import { feedback } from './prefs.svelte';
  import Icon from './Icon.svelte';
  import { t } from './i18n.svelte';
  let { items, storageKey }: { items: string[]; storageKey: string } = $props();

  function load(): boolean[] {
    try {
      const v = JSON.parse(localStorage.getItem(storageKey) ?? '[]');
      return Array.isArray(v) ? v : [];
    } catch {
      return [];
    }
  }
  let checked = $state<boolean[]>(load());
  $effect(() => {
    storageKey;
    checked = load();
  });
  const done = $derived(items.filter((_, i) => checked[i]).length);

  function toggle(i: number) {
    checked[i] = !checked[i];
    localStorage.setItem(storageKey, JSON.stringify(checked));
    feedback();
  }
  function reset() {
    checked = [];
    localStorage.removeItem(storageKey);
  }
</script>

<div class="cl">
  <div class="head">
    <span class="count" class:all={done === items.length && items.length > 0}>{done} / {items.length}</span>
    <button onclick={reset}>{t('checklistReset')}</button>
  </div>
  <ul>
    {#each items as item, i}
      <li>
        <button class:on={checked[i]} onclick={() => toggle(i)}>
          <span class="box">{#if checked[i]}<Icon name="check" size={17} />{/if}</span>
          <span>{item}</span>
        </button>
      </li>
    {/each}
  </ul>
</div>

<style>
  .cl {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .count {
    font-weight: 700;
    color: var(--accent);
  }
  .count {
    font-variant-numeric: tabular-nums;
  }
  .count.all {
    color: var(--green);
  }
  .head button {
    padding: 6px 12px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 6px;
  }
  li button {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    min-height: 56px;
    text-align: left;
    color: var(--text);
    border-radius: var(--radius);
    background: var(--card);
    box-shadow: inset 0 0.5px 0 color-mix(in srgb, var(--text) 15%, transparent), inset 0 0 0 0.5px var(--separator), 0 1px 2px rgb(0 0 0 / 0.35);
  }
  li button.on {
    background: color-mix(in srgb, var(--green) 10%, var(--card));
  }
  li button.on span:last-child {
    color: var(--label-3);
    text-decoration: line-through;
  }
  .box {
    width: 26px;
    height: 26px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 50%;
    border: 1.5px solid var(--label-3);
    color: var(--on-accent);
    transition: background-color 220ms var(--ease), border-color 220ms var(--ease), transform 300ms var(--spring);
  }
  li button.on .box {
    border-color: var(--green);
    background: var(--green);
    color: #04140a;
    transform: scale(1.06);
  }
</style>
