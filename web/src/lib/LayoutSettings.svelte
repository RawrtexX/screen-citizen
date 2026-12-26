<script lang="ts">
  // Einstellungen des ganzen Layouts im Gestalter: Name, Farben, Schiffe, Energieverteilung,
  // kopieren, teilen, löschen. Die Knöpfe selbst gestaltet man im Baukasten.
  import Icon from './Icon.svelte';
  import Lazy from './Lazy.svelte';
  import { lazy } from './lazy';
  import { t } from './i18n.svelte';
  import { allIds, uniqueId } from './editor';
  import { MFD_THEMES } from './mfd';
  import { powerTemplate } from './power';
  import { findShip, type ShipPower } from './ships';
  import type { Layout, LayoutMode } from './types';

  let {
    layout,
    detected,
    canDelete,
    oncopy,
    onshare,
    ondelete,
    onclose,
  }: {
    layout: Layout;
    detected: ShipPower | null;
    canDelete: boolean;
    oncopy: () => void;
    onshare: () => void;
    ondelete: () => void;
    onclose: () => void;
  } = $props();

  const powerGroup = $derived(layout.pages.flatMap((p) => p.groups).find((g) => g.power));

  function addPower() {
    const m = powerTemplate();
    const taken = allIds(layout);
    m.id = uniqueId('power', taken);
    for (const c of m.components) c.id = uniqueId(c.id, [...taken, ...m.components.filter((x) => x !== c).map((x) => x.id)]);
    layout.pages[0].groups.push({ title: t('power'), buttons: [], power: m });
  }
  function removePower() {
    if (!confirm(t('confirmRemovePower'))) return;
    for (const p of layout.pages) p.groups = p.groups.filter((g) => !g.power);
  }
  function addShip(cls: string) {
    layout.ships ??= [];
    if (!layout.ships.includes(cls)) layout.ships.push(cls);
  }
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('layoutSettings')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <div class="titlebar">
      <h2>{t('layoutSettings')}</h2>
      <button class="icon" onclick={onclose} aria-label={t('close')}><Icon name="close" size={18} /></button>
    </div>

    <section>
      <label class="f">{t('name')} <input bind:value={layout.name} maxlength="60" /></label>
      <label class="onfoot"><input type="checkbox" bind:checked={layout.onFoot} /> {t('onFootBadge')}</label>
    </section>

    <section>
      <h3>{t('lsColors')}</h3>
      <div class="fields">
        <label class="f"
          >{t('mfdTheme')}
          <select
            value={layout.theme.mfd ?? ''}
            onchange={(e) => {
              const v = (e.currentTarget as HTMLSelectElement).value;
              layout.theme.mfd = v || undefined;
            }}
          >
            <option value="auto">{t('mfdAuto')}</option>
            {#each MFD_THEMES as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
            <option value="">{t('mfdCustom')}</option>
          </select>
        </label>
        {#if !layout.theme.mfd}
          <label class="f">{t('background')} <input type="color" bind:value={layout.theme.background} /></label>
          <label class="f">{t('buttons')} <input type="color" bind:value={layout.theme.surface} /></label>
          <label class="f">{t('accent')} <input type="color" bind:value={layout.theme.accent} /></label>
          <label class="f">{t('text')} <input type="color" bind:value={layout.theme.text} /></label>
        {/if}
        <label class="f">{t('corners')} <input type="range" min="0" max="24" bind:value={layout.theme.radius} /></label>
      </div>
    </section>

    <section>
      <h3>{t('layoutShips')}</h3>
      <div class="fields">
        {#each layout.ships ?? [] as cls, i (cls)}
          <span class="chip">{findShip(cls)?.name ?? cls} <button onclick={() => layout.ships!.splice(i, 1)} title="✕">✕</button></span>
        {/each}
        <Lazy load={lazy.shipPicker} onpick={(s: { class: string }) => addShip(s.class)} current={detected} label={t('shipAdd')} />
      </div>
      <p class="hint">{t('layoutShipsHint')}</p>
      <label class="f"
        >{t('layoutMode')}
        <select value={layout.mode ?? 'none'} onchange={(e) => (layout.mode = e.currentTarget.value as LayoutMode)}>
          <option value="none">{t('layoutModeNone')}</option>
          <option value="mining">{t('layoutModeMining')}</option>
          <option value="salvage">{t('layoutModeSalvage')}</option>
          <option value="scan">{t('layoutModeScan')}</option>
        </select>
      </label>
      <p class="hint">{t('layoutModeHint')}</p>
    </section>

    <section>
      <h3>{t('power')}</h3>
      {#if powerGroup?.power}
        <p class="hint">{t('lsPowerHint')}</p>
        <Lazy load={lazy.powerEditor} module={powerGroup.power} takenIds={() => allIds(layout)} ship={detected ?? findShip(layout.ships?.[0]) ?? null} />
        <button class="danger" onclick={removePower}>{t('lsPowerRemove')}</button>
      {:else}
        <p class="hint">{t('lsPowerNone')}</p>
        <button onclick={addPower}>{t('addPower')}</button>
      {/if}
    </section>

    <section class="actions">
      <button onclick={oncopy}>{t('copyAsShip')}</button>
      <button onclick={onshare}>{t('share')}</button>
      <span class="spacer"></span>
      <button class="danger" onclick={ondelete} disabled={!canDelete}>{t('deleteLayout')}</button>
    </section>
  </div>
</div>

<style>
  .dialog {
    width: min(640px, 94vw);
    padding: 18px 22px 22px;
    max-height: 90vh;
    overflow-y: auto;
  }
  .titlebar {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    font-size: 1.2rem;
  }
  h3 {
    margin: 0 0 8px;
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--accent);
  }
  section {
    margin-top: 18px;
  }
  .fields {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 14px;
    align-items: center;
  }
  .f {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--label-2);
  }
  .onfoot {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 8px;
    color: var(--label-2);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 6px 4px 12px;
    border-radius: 999px;
    background: var(--fill);
  }
  .chip button {
    padding: 0 6px;
    background: transparent;
  }
  .actions {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .spacer {
    flex: 1;
  }
</style>
