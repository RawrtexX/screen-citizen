<script lang="ts">
  import Icon from './Icon.svelte';
  import { t, type Key } from './i18n.svelte';
  import { uniqueId } from './editor';
  import ShipPicker from './ShipPicker.svelte';
  import { componentsForShip, shipData, type ShipPower } from './ships';
  import type { PowerModule } from './types';

  let {
    module,
    takenIds,
    ship = null,
  }: { module: PowerModule; takenIds: () => string[]; ship?: ShipPower | null } = $props();

  function fromShip(s: ShipPower) {
    const next = componentsForShip($state.snapshot(module) as PowerModule, s);
    module.total = next.total;
    module.components = next.components;
  }

  const icons = ['weapons', 'shields', 'thrusters', 'quantum', 'coolers', 'lifesupport', 'radar', 'tractor', 'other'];

  function add() {
    const id = uniqueId('komponente', [...takenIds(), ...module.components.map((c) => c.id)]);
    module.components.push({ id, label: '', icon: 'other', max: 4, start: 0 });
  }

  // Leere Taste im Formular = keine Taste.
  function keyInput(e: Event): string | undefined {
    const v = (e.currentTarget as HTMLInputElement).value.trim();
    return v === '' ? undefined : v;
  }
</script>

<div class="pe">
  <div class="top">
    <label>{t('powerTotal')} <input type="number" min="1" max="64" bind:value={module.total} /></label>
    <label>{t('powerResetKey')} <input value={module.reset ?? ''} oninput={(e) => (module.reset = keyInput(e))} placeholder="F8" /></label>
    <label><input type="checkbox" class="cb" checked={!!module.auto} onchange={(e) => (module.auto = (e.currentTarget as HTMLInputElement).checked || undefined)} /> {t('powerAuto')}</label>
  </div>
  <div class="top">
    <span>{t('powerFromShip')}:</span>
    <ShipPicker onpick={fromShip} current={ship} label={t('powerApply')} />
  </div>
  <table>
    <thead>
      <tr>
        <th>{t('powerIcon')}</th><th>{t('powerComponent')}</th><th>{t('powerMax')}</th><th>{t('powerStart')}</th>
        <th>{t('powerUp')}</th><th>{t('powerDown')}</th><th></th>
      </tr>
    </thead>
    <tbody>
      {#each module.components as c, i (c.id)}
        <tr>
          <td>
            <div class="iconsel">
              <Icon name={c.icon} size={20} />
              <select bind:value={c.icon}>
                {#each icons as ic}<option value={ic}>{t(`comp_${ic}` as Key)}</option>{/each}
              </select>
            </div>
          </td>
          <td><input bind:value={c.label} placeholder={t(`comp_${c.icon || 'other'}` as Key)} maxlength="20" /></td>
          <td><input type="number" min="1" max="32" bind:value={c.max} /></td>
          <td><input type="number" min="0" max={c.max} bind:value={c.start} /></td>
          <td><input value={c.up ?? ''} oninput={(e) => (c.up = keyInput(e))} /></td>
          <td><input value={c.down ?? ''} oninput={(e) => (c.down = keyInput(e))} /></td>
          <td>
            <button title="▲" onclick={() => i > 0 && module.components.splice(i - 1, 0, ...module.components.splice(i, 1))}>◀</button>
            <button class="danger" onclick={() => module.components.splice(i, 1)} disabled={module.components.length <= 1}>✕</button>
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
  <button onclick={add} disabled={module.components.length >= 12}>{t('powerAdd')}</button>
  <p class="hint">{t('powerFittingHint')}</p>
  <p class="hint">{t('shipDataCredit', { version: shipData.gameVersion })}</p>
</div>

<style>
  .pe {
    background: var(--surface);
    border: 2px dashed color-mix(in srgb, var(--accent) 50%, transparent);
    border-radius: var(--radius);
    padding: 12px;
    font-size: 0.85rem;
    overflow-x: auto;
  }
  .top {
    display: flex;
    gap: 14px;
    flex-wrap: wrap;
    margin-bottom: 10px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  table {
    border-collapse: collapse;
    width: 100%;
    margin-bottom: 8px;
  }
  th {
    text-align: left;
    font-weight: 500;
    opacity: 0.7;
    padding: 4px;
  }
  td {
    padding: 3px 4px;
  }
  input,
  select {
    font: inherit;
    color: var(--text);
    background: var(--bg);
    border: 1px solid color-mix(in srgb, var(--accent) 45%, transparent);
    border-radius: 6px;
    padding: 5px 6px;
    width: 100%;
    min-width: 3.5em;
  }
  input.cb {
    width: auto;
    min-width: 0;
  }
  input[type='number'] {
    width: 4.5em;
  }
  .iconsel {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  button {
    padding: 6px 10px;
    border-radius: 6px;
    border: 1px solid var(--accent);
    background: transparent;
  }
  .danger {
    border-color: #ff5b5b;
    color: #ff8a80;
  }
  .hint {
    opacity: 0.6;
    font-size: 0.75rem;
  }
</style>
