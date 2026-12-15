<script lang="ts">
  import PanelButton from './PanelButton.svelte';
  import { moveTo, phonePlaces, resize, rowsUsed, type Cell } from './grid';
  import { prefs } from './prefs.svelte';
  import type { Button } from './types';

  // Zeilenhöhe am PC/Tablet je nach eingestellter Knopfgröße.
  const ROWS = { small: 64, medium: 84, large: 104 } as const;
  // Handy: quadratische Felder, höchstens so groß.
  const MAX_CELL = { small: 72, medium: 96, large: 160 } as const;

  let {
    buttons,
    columns,
    phoneColumns = 4,
    phoneEdit = false,
    editing,
    isActive,
    onpress,
    onrelease,
    onselect,
    onaddAt,
  }: {
    buttons: Button[];
    columns: number;
    phoneColumns?: number;
    /** Editor in der Handy-Ansicht: bearbeitet `button.phone`. */
    phoneEdit?: boolean;
    editing: boolean;
    isActive: (b: Button) => boolean;
    onpress: (b: Button) => void;
    onrelease: (b: Button) => void;
    onselect: (index: number) => void;
    onaddAt: (col: number, row: number) => void;
  } = $props();

  let gridEl: HTMLDivElement;
  let width = $state(typeof window === 'undefined' ? 1200 : window.innerWidth);
  let gridWidth = $state(0);
  // Handy hochkant oder Handy-Ansicht im Editor: quadratisches Raster mit eigenen Plätzen.
  const phone = $derived(phoneEdit || (!editing && width < 640));
  const cols = $derived(phone ? phoneColumns : columns);
  const GAP = $derived(phone ? 8 : 10);
  /** Plätze im Raster: am Handy die Handy-Plätze (im Editor direkt, sonst als Kopie). */
  const cells = $derived<Cell[]>(phone ? (editing ? buttons.map((b) => b.phone ?? { span: 1, rows: 1 }) : phonePlaces(buttons, cols)) : buttons);
  const cell = $derived.by(() => {
    if (!phone) return { w: 0, h: ROWS[prefs.buttonSize] };
    const full = gridWidth > 0 ? (gridWidth - GAP * (cols - 1)) / cols : 80;
    const w = Math.floor(Math.min(full, MAX_CELL[prefs.buttonSize]));
    return { w, h: w };
  });
  let drag = $state<{ index: number; kind: 'move' | 'resize'; x: number; y: number; dx: number; dy: number; active: boolean } | null>(null);

  const rows = $derived(editing ? rowsUsed(cells) + 1 : 0);
  const emptyCells = $derived.by(() => {
    if (!editing) return [];
    const taken = new Set<string>();
    for (const b of cells)
      for (let c = 0; c < b.span; c++) for (let r = 0; r < (b.rows ?? 1); r++) taken.add(`${(b.col ?? 1) + c}:${(b.row ?? 1) + r}`);
    const out: { col: number; row: number }[] = [];
    for (let row = 1; row <= rows; row++) for (let col = 1; col <= cols; col++) if (!taken.has(`${col}:${row}`)) out.push({ col, row });
    return out;
  });

  function cellSize() {
    const w = gridEl.getBoundingClientRect().width;
    return { cw: phone ? cell.w + GAP : (w - GAP * (cols - 1)) / cols + GAP, ch: cell.h + GAP };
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
    const b = cells[d.index];
    const dc = Math.round(d.dx / cw);
    const dr = Math.round(d.dy / ch);
    if (d.kind === 'move') moveTo(cells, d.index, (b.col ?? 1) + dc, (b.row ?? 1) + dr, cols);
    else resize(cells, d.index, b.span + dc, (b.rows ?? 1) + dr, cols);
  }

  function place(b: Cell): string {
    const col = b.col !== undefined ? `${b.col} / span ${b.span}` : `span ${b.span}`;
    const row = b.row !== undefined ? `${b.row} / span ${b.rows ?? 1}` : `span ${b.rows ?? 1}`;
    return `grid-column:${col};grid-row:${row}`;
  }
</script>

<svelte:window bind:innerWidth={width} />

<div class="wrap" bind:clientWidth={gridWidth}>
<div
  class="grid"
  class:editing
  class:square={phone}
  bind:this={gridEl}
  style:grid-template-columns={phone ? `repeat(${cols}, ${cell.w}px)` : `repeat(${cols}, minmax(0, 1fr))`}
  style:grid-auto-rows="{cell.h}px"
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
      style={place(cells[i])}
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
</div>

<style>
  .wrap {
    min-width: 0;
  }
  .grid.square {
    justify-content: center;
  }
  /* Kleine quadratische Knöpfe: etwas kleinere Schrift, weniger Innenabstand. */
  .square .cell :global(.btn) {
    padding: 6px 4px;
    gap: 4px;
    font-size: 0.82rem;
  }
  .square .cell :global(.btn .key) {
    font-size: 0.75rem;
    padding: 1px 5px;
  }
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
