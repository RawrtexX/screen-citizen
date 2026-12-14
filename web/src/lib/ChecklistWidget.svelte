<script lang="ts">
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
    navigator.vibrate?.(8);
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
          <span class="box">{#if checked[i]}<Icon name="check" size={22} />{/if}</span>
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
  .count.all {
    color: #3ddc84;
  }
  .head button {
    font: inherit;
    color: var(--text);
    background: transparent;
    border: 1px solid color-mix(in srgb, var(--accent) 50%, transparent);
    border-radius: 8px;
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
    font: inherit;
    color: var(--text);
    background: var(--surface);
    border: 2px solid color-mix(in srgb, var(--accent) 30%, transparent);
    border-radius: var(--radius);
  }
  li button.on {
    border-color: #3ddc84;
    background: color-mix(in srgb, #3ddc84 12%, var(--surface));
  }
  li button.on span:last-child {
    opacity: 0.6;
    text-decoration: line-through;
  }
  .box {
    width: 26px;
    height: 26px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 6px;
    border: 2px solid color-mix(in srgb, var(--accent) 60%, transparent);
    color: #3ddc84;
  }
  li button.on .box {
    border-color: #3ddc84;
  }
</style>
