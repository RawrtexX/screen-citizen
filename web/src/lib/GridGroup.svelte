<script lang="ts">
  import PanelButton from './PanelButton.svelte';
  import { moveTo, resize, rowsUsed } from './grid';
  import type { Button } from './types';

  const GAP = 10;
  const ROW = 84;

  let {
    buttons,
    columns,
    editing,
    isActive,
    onpress,
    onrelease,
    onselect,
    onaddAt,
  }: {
    buttons: Button[];
    columns: number;
    editing: boolean;
    isActive: (b: Button) => boolean;
    onpress: (b: Button) => void;
    onrelease: (b: Button) => void;
    onselect: (index: number) => void;
    onaddAt: (col: number, row: number) => void;
  } = $props();

  let gridEl: HTMLDivElement;
  let width = $state(typeof window === 'undefined' ? 1200 : window.innerWidth);
  // Auf schmalen Bildschirmen (Handy hochkant) höchstens 2 Spalten, in Layout-Reihenfolge.
  const compact = $derived(!editing && width < 640 && columns > 2);
  const cols = $derived(compact ? 2 : columns);
  let drag = $state<{ index: number; kind: 'move' | 'resize'; x: number; y: number; dx: number; dy: number; active: boolean } | null>(null);

  const rows = $derived(editing ? rowsUsed(buttons) + 1 : 0);
  const emptyCells = $derived.by(() => {
    if (!editing) return [];
    const taken = new Set<string>();
    for (const b of buttons)
      for (let c = 0; c < b.span; c++) for (let r = 0; r < (b.rows ?? 1); r++) taken.add(`${(b.col ?? 1) + c}:${(b.row ?? 1) + r}`);
    const cells: { col: number; row: number }[] = [];
    for (let row = 1; row <= rows; row++) for (let col = 1; col <= columns; col++) if (!taken.has(`${col}:${row}`)) cells.push({ col, row });
    return cells;
  });

  function cellSize() {
    const w = gridEl.getBoundingClientRect().width;
    return { cw: (w - GAP * (columns - 1)) / columns + GAP, ch: ROW + GAP };
  }

  function start(e: PointerEvent, index: number, kind: 'move' | 'resize') {
    if (!editing) return;
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = { index, kind, x: e.clientX, y: e.clientY, dx: 0, dy: 0, active: kind === 'resize' };
  }

  function moveEv(e: PointerEvent) {
    if (!drag) return;
    drag.dx = e.clientX - drag.x;
    drag.dy = e.clientY - drag.y;
    if (!drag.active && Math.hypot(drag.dx, drag.dy) > 8) drag.active = true;
  }

  function end() {
    if (!drag) return;
    const d = drag;
    drag = null;
    if (!d.active) {
      onselect(d.index);
      return;
    }
    const { cw, ch } = cellSize();
    const b = buttons[d.index];
    const dc = Math.round(d.dx / cw);
    const dr = Math.round(d.dy / ch);
    if (d.kind === 'move') moveTo(buttons, d.index, (b.col ?? 1) + dc, (b.row ?? 1) + dr, columns);
    else resize(buttons, d.index, b.span + dc, (b.rows ?? 1) + dr, columns);
  }

  function place(b: Button): string {
    if (compact) return `grid-column:span ${Math.min(b.span, 2)};grid-row:span 1`;
    const col = b.col !== undefined ? `${b.col} / span ${b.span}` : `span ${b.span}`;
    const row = b.row !== undefined ? `${b.row} / span ${b.rows ?? 1}` : `span ${b.rows ?? 1}`;
    return `grid-column:${col};grid-row:${row}`;
  }
</script>

<svelte:window bind:innerWidth={width} />

<div
  class="grid"
  class:editing
  bind:this={gridEl}
  style:grid-template-columns="repeat({cols}, minmax(0, 1fr))"
  style:grid-auto-rows="{ROW}px"
  style:gap="{GAP}px"
>
  {#each emptyCells as c (`${c.col}:${c.row}`)}
    <button class="empty" style="grid-column:{c.col};grid-row:{c.row}" onclick={() => onaddAt(c.col, c.row)} aria-label="+">+</button>
  {/each}
  {#each buttons as b, i (b.id)}
    {@const d = drag?.index === i && drag.active ? drag : null}
    <div
      class="cell"
      role="presentation"
      class:dragging={!!d}
      style={place(b)}
      style:transform={d?.kind === 'move' ? `translate(${d.dx}px, ${d.dy}px)` : null}
      style:width={d?.kind === 'resize' ? `calc(100% + ${d.dx}px)` : null}
      style:height={d?.kind === 'resize' ? `calc(100% + ${d.dy}px)` : null}
      onpointerdown={(e) => start(e, i, 'move')}
      onpointermove={moveEv}
      onpointerup={end}
      onpointercancel={() => (drag = null)}
    >
      <PanelButton button={b} active={isActive(b)} onpress={() => onpress(b)} onrelease={() => onrelease(b)} />
      {#if editing}
        <span
          class="handle"
          role="presentation"
          onpointerdown={(e) => start(e, i, 'resize')}
          onpointermove={moveEv}
          onpointerup={end}
        ></span>
      {/if}
    </div>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-auto-flow: row dense;
  }
  .cell {
    position: relative;
    display: grid;
    min-width: 0;
    z-index: 1;
  }
  .cell :global(.btn) {
    min-height: 0;
    height: 100%;
  }
  .editing .cell {
    touch-action: none;
    cursor: grab;
  }
  .editing .cell :global(.btn) {
    pointer-events: none;
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--accent) 45%, transparent),
      0 1px 2px rgb(0 0 0 / 0.35);
  }
  .editing .cell:hover :global(.btn) {
    box-shadow:
      inset 0 0 0 1.5px var(--accent),
      0 4px 14px rgb(0 0 0 / 0.4);
  }
  .cell.dragging {
    z-index: 5;
    opacity: 0.92;
    cursor: grabbing;
    filter: drop-shadow(0 14px 24px rgb(0 0 0 / 0.5));
  }
  .handle {
    position: absolute;
    right: 2px;
    bottom: 2px;
    width: 22px;
    height: 22px;
    border-right: 3px solid var(--accent);
    border-bottom: 3px solid var(--accent);
    border-bottom-right-radius: var(--radius);
    opacity: 0.8;
    cursor: nwse-resize;
    touch-action: none;
  }
  .empty {
    border: 1px dashed var(--separator);
    border-radius: var(--radius);
    background: transparent;
    color: var(--label-3);
    font-size: 1.4rem;
    font-weight: 300;
    z-index: 0;
  }
  .empty:hover {
    background: var(--tint);
    color: var(--accent);
    border-color: color-mix(in srgb, var(--accent) 40%, transparent);
  }
</style>
