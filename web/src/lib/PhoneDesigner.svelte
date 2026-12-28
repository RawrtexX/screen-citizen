<script lang="ts">
  // Handy gestalten: Ein 16:9-Raster wie der Handy-Bildschirm quer, daneben ein Baukasten.
  // Funktionen aus dem Baukasten auf das Raster ziehen (oder antippen), Knöpfe verschieben,
  // an der Ecke vergrößern, rechts Beschriftung, Symbol und Farblinie einstellen.
  import PanelButton from './PanelButton.svelte';
  import Glyph from './Glyph.svelte';
  import { GLYPH_NAMES, suggestGlyph } from './glyphs';
  import Lazy from './Lazy.svelte';
  import { lazy } from './lazy';
  import { t } from './i18n.svelte';
  import { tr } from './labels';
  import { assignAction, searchActions } from './actions';
  import DisplayTile from './DisplayTile.svelte';
  import { SHOWS, displaySize, statusPage } from './displays';
  import { fits, moveTo, placeAll, resize, rowsUsed } from './grid';
  import { PHONE_MAX_PAGES, defaultSize, fontFor, phoneButton, phoneRows, rescale } from './phone';
  import { allIds, uniqueId } from './editor';
  import LayoutSettings from './LayoutSettings.svelte';
  import PresetDialog from './PresetDialog.svelte';
  import type { Api } from './api';
  import type { ShipPower } from './ships';
  import type { Button, KeybindAction, Layout, PhoneLayout, PhonePage, Show } from './types';

  let {
    layout,
    actions,
    saving,
    onsave,
    oncancel,
    api,
    detected,
    canDelete,
    oncopy,
    onshare,
    ondelete,
    onrestore,
    footName = null,
  }: {
    layout: Layout;
    actions: KeybindAction[];
    saving: boolean;
    onsave: () => void;
    oncancel: () => void;
    api: Api;
    detected: ShipPower | null;
    canDelete: boolean;
    oncopy: () => void;
    onshare: () => void;
    ondelete: () => void;
    /** Stand aus einem Preset oder dem Original in den Gestalter übernehmen. */
    onrestore: (l: Layout) => void;
    /** Name des „Zu Fuß“-Layouts, dessen Seite das Handy zeigt, solange dieses Layout keine eigene hat. */
    footName?: string | null;
  } = $props();
  let showSettings = $state(false);
  let showPresets = $state(false);

  const ph = $derived(layout.phone as PhoneLayout);
  let pageIdx = $state(0);
  const page = $derived(ph.pages[Math.min(pageIdx, ph.pages.length - 1)]);
  const hasFoot = $derived(ph.pages.some((p) => p.foot));
  const firstShip = $derived(ph.pages.findIndex((p) => !p.foot));
  /** Seite als „Zu Fuß“ markieren: solche Seiten stehen immer vor den Schiffsseiten. */
  function setFoot(on: boolean) {
    const cur = page;
    cur.foot = on || undefined;
    const sorted = [...ph.pages.filter((p) => p.foot), ...ph.pages.filter((p) => !p.foot)];
    ph.pages.splice(0, ph.pages.length, ...sorted);
    pageIdx = Math.max(0, ph.pages.findIndex((p) => p.id === cur.id));
  }
  const hasPower = $derived(layout.pages.some((p) => p.groups.some((g) => g.power)));
  const cols = $derived(ph.columns);
  const rows = $derived(phoneRows(cols));

  let areaW = $state(0);
  let areaH = $state(0);
  const cell = $derived(Math.max(10, Math.floor(Math.min((areaW - 28) / cols, (areaH - 28) / rows))));
  let canvas: HTMLDivElement | undefined = $state();

  let selected = $state<number | null>(null);
  const sel = $derived(selected !== null ? page.buttons[selected] : undefined);
  let showMore = $state(false);

  let msg = $state<string | null>(null);
  let msgTimer: ReturnType<typeof setTimeout>;
  function say(m: string) {
    msg = m;
    clearTimeout(msgTimer);
    msgTimer = setTimeout(() => (msg = null), 2800);
  }

  // ---------- Baukasten ----------
  interface Item {
    label: string;
    sub?: string;
    seed: string;
    apply?: (b: Button) => void;
    blank?: boolean;
    show?: Show;
  }
  let tab = $state<'game' | 'mine' | 'show'>('game');
  let query = $state('');
  const hits = $derived(searchActions(actions, query, 40));
  const gameItems = $derived<{ a: KeybindAction; item: Item }[]>(
    hits.map((a) => ({
      a,
      item: {
        label: a.label.replace(/\s*\((Toggle|Tap|Hold|Long Press)\)\s*/gi, ' ').trim(),
        sub: a.direct ? t('directOnly') : (a.key ?? ''),
        seed: a.action,
        apply: (b) => {
          b.label = '';
          assignAction(b, a);
          b.icon = suggestGlyph(b.label, a.action);
        },
      },
    })),
  );
  const mine = $derived(
    layout.pages.flatMap((p) =>
      p.groups
        .filter((g) => g.buttons.length)
        .map((g) => ({
          title: `${tr(p.title)}${g.title ? ' › ' + tr(g.title) : ''}`,
          items: g.buttons.map<Item>((src) => ({
            label: src.label,
            sub: src.key,
            seed: src.id,
            apply: (b) => {
              Object.assign(b, {
                key: src.key,
                mode: src.mode,
                holdMs: src.holdMs,
                toggle: src.toggle,
                color: src.color,
                icon: src.icon,
                action: src.action,
                direct: src.direct,
                then: src.then ? structuredClone($state.snapshot(src.then)) : undefined,
              });
            },
          })),
        })),
    ),
  );
  const blank: Item = { label: t('newButton'), seed: 'knopf', blank: true };

  const displays = $derived<Item[]>(SHOWS.map((show) => ({ label: t(`show_${show}`), seed: `show-${show}`, show })));
  const sizeOf = (item: Item | undefined) => (item?.show ? displaySize(cols) : defaultSize(cols));

  /** Fertige Seite mit allen Anzeigen anhängen. */
  function addStatusPage() {
    if (ph.pages.length >= PHONE_MAX_PAGES) return say(t('pdPagesFull'));
    ph.pages.push(statusPage(layout, t('statusPage'), cols));
    pageIdx = ph.pages.length - 1;
    selected = null;
  }

  function build(item: Item): Button {
    const b = phoneButton(layout, { label: item.show ? '' : item.label, id: item.seed, show: item.show }, sizeOf(item));
    item.apply?.(b);
    return b;
  }

  function addAt(item: Item, col: number, row: number) {
    const b = build(item);
    b.col = col;
    b.row = row;
    page.buttons.push(b);
    selected = page.buttons.length - 1;
    if (item.blank) showMore = true;
  }

  /** Erste freie Stelle für einen Knopf dieser Größe (sonst etwas kleiner). */
  function freeSpot(span: number, rowsN: number) {
    for (let s = span, r = rowsN; s >= 1; s--, r = Math.max(1, r - 1))
      for (let row = 1; row + r - 1 <= rows; row++)
        for (let col = 1; col + s - 1 <= cols; col++)
          if (fits(page.buttons, { col, row, span: s, rows: r }, cols, rows)) return { col, row, span: s, rows: r };
    return null;
  }

  function addFirstFree(item: Item) {
    const d = sizeOf(item);
    const spot = freeSpot(d.span, d.rows);
    if (!spot) return say(t('pdFull'));
    addAt(item, spot.col, spot.row);
    const b = page.buttons[page.buttons.length - 1];
    b.span = spot.span;
    b.rows = spot.rows;
  }

  // ---------- Ziehen ----------
  type Drag = { kind: 'new' | 'move' | 'resize'; item?: Item; index?: number; x0: number; y0: number; x: number; y: number; active: boolean };
  let drag = $state<Drag | null>(null);

  function startNew(e: PointerEvent, item: Item) {
    if (e.button > 0) return;
    e.preventDefault();
    drag = { kind: 'new', item, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, active: false };
  }
  function startMove(e: PointerEvent, index: number) {
    if (e.button > 0) return;
    e.preventDefault();
    e.stopPropagation();
    drag = { kind: 'move', index, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, active: false };
  }
  function startResize(e: PointerEvent, index: number) {
    if (e.button > 0) return;
    e.preventDefault();
    e.stopPropagation();
    selected = index;
    drag = { kind: 'resize', index, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, active: true };
  }
  function onmove(e: PointerEvent) {
    if (!drag) return;
    drag.x = e.clientX;
    drag.y = e.clientY;
    if (!drag.active && Math.hypot(drag.x - drag.x0, drag.y - drag.y0) > 6) drag.active = true;
  }

  const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

  /** Wohin würde der gezogene Knopf jetzt gesetzt? (null: nicht über dem Raster) */
  function targetOf(d: Drag): { col: number; row: number; span: number; rows: number; ok: boolean } | null {
    if (!canvas) return null;
    const r = canvas.getBoundingClientRect();
    if (d.kind === 'new') {
      if (d.x < r.left || d.x > r.right || d.y < r.top || d.y > r.bottom) return null;
      const { span, rows: n } = sizeOf(d.item);
      const col = clamp(Math.round((d.x - r.left) / cell - span / 2) + 1, 1, cols - span + 1);
      const row = clamp(Math.round((d.y - r.top) / cell - n / 2) + 1, 1, rows - n + 1);
      const p = { col, row, span, rows: n };
      if (fits(page.buttons, p, cols, rows)) return { ...p, ok: true };
      // Besetzt: nächste freie Stelle in der Nähe nehmen.
      let best: { col: number; row: number; d: number } | null = null;
      for (let r = 1; r + n - 1 <= rows; r++)
        for (let c = 1; c + span - 1 <= cols; c++) {
          const d = Math.hypot(c - col, r - row);
          if (d <= 4 && (!best || d < best.d) && fits(page.buttons, { col: c, row: r, span, rows: n }, cols, rows)) best = { col: c, row: r, d };
        }
      return best ? { col: best.col, row: best.row, span, rows: n, ok: true } : { ...p, ok: false };
    }
    const b = page.buttons[d.index!];
    if (!b) return null;
    const dc = Math.round((d.x - d.x0) / cell);
    const dr = Math.round((d.y - d.y0) / cell);
    if (d.kind === 'move') {
      const p = { col: clamp((b.col ?? 1) + dc, 1, cols - b.span + 1), row: clamp((b.row ?? 1) + dr, 1, rows - b.rows + 1), span: b.span, rows: b.rows };
      return { ...p, ok: fits(page.buttons, p, cols, rows, d.index) };
    }
    const p = { col: b.col ?? 1, row: b.row ?? 1, span: clamp(b.span + dc, 1, cols - (b.col ?? 1) + 1), rows: clamp(b.rows + dr, 1, rows - (b.row ?? 1) + 1) };
    return { ...p, ok: fits(page.buttons, p, cols, rows, d.index) };
  }
  const preview = $derived(drag?.active ? targetOf(drag) : null);

  function onup() {
    if (!drag) return;
    const d = drag;
    drag = null;
    if (d.kind === 'new') {
      if (!d.active) return addFirstFree(d.item!);
      const tg = targetOf(d);
      if (!tg) return;
      if (tg.ok) addAt(d.item!, tg.col, tg.row);
      else say(t('pdFull'));
      return;
    }
    if (!d.active) {
      selected = d.index!;
      return;
    }
    const tg = targetOf(d);
    if (!tg) return;
    if (d.kind === 'move') {
      if (moveTo(page.buttons, d.index!, tg.col, tg.row, cols, rows)) selected = d.index!;
      else say(t('pdFull'));
    } else if (!resize(page.buttons, d.index!, tg.span, tg.rows, cols, rows)) say(t('pdFull'));
  }

  // ---------- Auswahl ----------
  function removeSelected() {
    if (selected === null) return;
    page.buttons.splice(selected, 1);
    selected = null;
    showMore = false;
  }
  function step(dw: number, dh: number) {
    if (selected === null || !sel) return;
    if (!resize(page.buttons, selected, sel.span + dw, sel.rows + dh, cols, rows)) say(t('pdFull'));
  }
  function setIcon(v: string) {
    if (!sel) return;
    const s = Array.from(v).slice(0, 8).join('');
    sel.icon = s || undefined;
  }
  const COLORS = ['#ff9a2e', '#36c6f4', '#4ade80', '#fbbf24', '#f87171', '#c084fc', '#f472b6', '#e7eff8'];

  // ---------- Seiten und Raster ----------
  function addPage() {
    if (ph.pages.length >= PHONE_MAX_PAGES) return;
    const ids = [...ph.pages.map((p) => p.id), ...allIds(layout)];
    ph.pages.push({ id: uniqueId('handy', ids), title: `${t('page')} ${ph.pages.length + 1}`, buttons: [] });
    pageIdx = ph.pages.length - 1;
    selected = null;
  }
  function removePage() {
    if (ph.pages.length <= 1) return;
    if (page.buttons.length && !confirm(t('confirmDeletePage', { name: page.title }))) return;
    ph.pages.splice(ph.pages.indexOf(page), 1);
    pageIdx = Math.max(0, pageIdx - 1);
    selected = null;
  }
  function setColumns(n: number) {
    const from = ph.columns;
    if (n === from) return;
    const lost: Button[] = [];
    for (const p of [...ph.pages]) lost.push(...rescale(p, from, n));
    ph.columns = n;
    if (lost.length) {
      // Was im gröberen Raster nicht mehr Platz hat, kommt auf eine eigene Seite – nichts geht verloren.
      const ids = [...ph.pages.map((p) => p.id), ...allIds(layout)];
      const extra: PhonePage = { id: uniqueId('handy', ids), title: `${t('page')} ${ph.pages.length + 1}`, buttons: [] };
      const rows = phoneRows(n);
      for (const b of lost) {
        b.col = b.row = undefined;
        b.span = Math.min(b.span, n);
        b.rows = Math.min(b.rows, rows);
        extra.buttons.push(b);
      }
      placeAll(extra.buttons, n);
      if (ph.pages.length < PHONE_MAX_PAGES && rowsUsed(extra.buttons) <= rows) {
        ph.pages.push(extra);
        say(t('pdRescaleMoved', { n: String(lost.length) }));
      } else say(t('pdRescaleLost', { n: String(lost.length) }));
    }
    selected = null;
  }
  function key(e: KeyboardEvent) {
    const tag = (e.target as HTMLElement)?.tagName;
    if (showMore || tag === 'INPUT' || tag === 'SELECT' || tag === 'TEXTAREA') return;
    if ((e.key === 'Delete' || e.key === 'Backspace') && selected !== null) {
      e.preventDefault();
      removeSelected();
    } else if (e.key === 'Escape') selected = null;
  }

  const cur = $derived(sel ? actions.find((a) => a.action === sel.action) : undefined);
  const px = (n: number) => `${n * cell}px`;
</script>

<svelte:window onpointermove={onmove} onpointerup={onup} onpointercancel={() => (drag = null)} onkeydown={key} />

<div class="designer" role="dialog" aria-label={t('pdTitle')} class:dragging={!!drag?.active}>
  <header class="top">
    <h2>{layout.name}</h2>
    <button onclick={() => (showSettings = true)}>{t('layoutSettings')}</button>
    <button onclick={() => (showPresets = true)}>{t('presets')}</button>
    <div class="pages" role="tablist" aria-label={t('page')}>
      {#if !hasFoot && footName && !layout.onFoot}<span class="auto" title={t('pdFootFallbackHint', { name: footName })}>{t('pdFootTag')} · {t('pdFootAuto')}</span>{/if}
      {#each ph.pages as p, i (p.id)}
        <button role="tab" aria-selected={p === page} class:cur={p === page} onclick={() => ((pageIdx = i), (selected = null))}>{#if p.foot}<small class="foot">{t('pdFootTag')}</small> {/if}{tr(p.title)}</button>
        {#if i === firstShip && hasPower}<span class="auto" title={t('pdPowerPage')}>⚡ {t('power')}</span>{/if}
      {/each}
      <button onclick={addPage} disabled={ph.pages.length >= PHONE_MAX_PAGES} title={t('addPage')} aria-label={t('addPage')}>＋</button>
    </div>
    <label class="inl">{t('pdPageName')} <input bind:value={page.title} maxlength="30" /></label>
    <label class="inl chk" title={t('pdFootHint')}><input type="checkbox" checked={!!page.foot} onchange={(e) => setFoot(e.currentTarget.checked)} /> {t('pdFootCheck')}</label>
    <button class="danger" onclick={removePage} disabled={ph.pages.length <= 1}>{t('deletePage')}</button>
    <span class="spacer"></span>
    <div class="seg" role="group" aria-label={t('pdGrid')}>
      <span class="lbl">{t('pdGrid')}</span>
      <button class:cur={cols === 12} onclick={() => setColumns(12)}>{t('pdGridCoarse')}</button>
      <button class:cur={cols === 16} onclick={() => setColumns(16)}>{t('pdGridNormal')}</button>
      <button class:cur={cols === 24} onclick={() => setColumns(24)}>{t('pdGridFine')}</button>
    </div>
  </header>

  <aside class="kit" aria-label={t('pdKit')}>
    <h3>{t('pdKit')}</h3>
    <div
      class="chip blank"
      role="button"
      tabindex="0"
      onpointerdown={(e) => startNew(e, blank)}
      onkeydown={(e) => e.key === 'Enter' && addFirstFree(blank)}
    >＋ {t('pdBlank')}</div>
    <div class="seg tabs" role="tablist">
      <button role="tab" aria-selected={tab === 'game'} class:cur={tab === 'game'} onclick={() => (tab = 'game')}>{t('pdGame')}</button>
      <button role="tab" aria-selected={tab === 'mine'} class:cur={tab === 'mine'} onclick={() => (tab = 'mine')}>{t('pdMine')}</button>
      <button role="tab" aria-selected={tab === 'show'} class:cur={tab === 'show'} onclick={() => (tab = 'show')}>{t('pdShows')}</button>
    </div>
    <div class="list">
      {#if tab === 'game'}
        <input bind:value={query} placeholder={t('pdSearch')} autocapitalize="off" spellcheck="false" />
        {#each gameItems as g (g.a.action)}
          <div class="chip" role="button" tabindex="0" onpointerdown={(e) => startNew(e, g.item)} onkeydown={(e) => e.key === 'Enter' && addFirstFree(g.item)}>
            <span class="n">{g.item.label}</span><small>{g.a.category}</small><kbd>{g.item.sub}</kbd>
          </div>
        {:else}
          <p class="hint">{query ? t('pdNoHits') : actions.length ? t('pdSearchHint') : t('pdNoActions')}</p>
        {/each}
      {:else if tab === 'show'}
        <button class="whole" onclick={addStatusPage}>＋ {t('pdStatusPage')}</button>
        {#each displays as it (it.seed)}
          <div class="chip" role="button" tabindex="0" onpointerdown={(e) => startNew(e, it)} onkeydown={(e) => e.key === 'Enter' && addFirstFree(it)}>
            <span class="n">{it.label}</span>
          </div>
        {/each}
        <p class="hint">{t('pdShowsHint')}</p>
      {:else}
        {#each mine as grp (grp.title)}
          <details open={mine.length < 3}>
            <summary>{grp.title}</summary>
            {#each grp.items as it (it.seed)}
              <div class="chip" role="button" tabindex="0" onpointerdown={(e) => startNew(e, it)} onkeydown={(e) => e.key === 'Enter' && addFirstFree(it)}>
                <span class="n">{tr(it.label)}</span><kbd>{it.sub}</kbd>
              </div>
            {/each}
          </details>
        {:else}
          <p class="hint">{t('pdNoMine')}</p>
        {/each}
      {/if}
    </div>
    <p class="hint">{t('pdDragHint')}</p>
  </aside>

  <section class="area" bind:clientWidth={areaW} bind:clientHeight={areaH}>
    {#if cell > 0}
      <div
        class="canvas"
        bind:this={canvas}
        style:width={px(cols)}
        style:height={px(rows)}
        style:--c="{cell}px"
        role="presentation"
        onpointerdown={() => (selected = null)}
      >
        {#each page.buttons as b, i (b.id)}
          {@const moving = drag?.active && drag.kind === 'move' && drag.index === i}
          {@const sizing = drag?.active && drag.kind === 'resize' && drag.index === i}
          <div
            class="item"
            class:sel={selected === i}
            class:moving
            role="presentation"
            style:left={px((b.col ?? 1) - 1)}
            style:top={px((b.row ?? 1) - 1)}
            style:width={px(b.span)}
            style:height={px(b.rows)}
            style:transform={moving && drag ? `translate(${drag.x - drag.x0}px, ${drag.y - drag.y0}px)` : null}
            onpointerdown={(e) => startMove(e, i)}
          >
            {#if b.show}
              <DisplayTile kind={b.show} live={null} sample />
            {:else}
              <PanelButton button={b}  fs={fontFor(b.span * cell, b.rows * cell)} onpress={() => {}} onrelease={() => {}} />
            {/if}
            {#if selected === i && !moving}
              <span class="handle" role="presentation" onpointerdown={(e) => startResize(e, i)}></span>
            {/if}
          </div>
        {/each}
        {#if preview}
          <div class="ghost" class:bad={!preview.ok} style:left={px(preview.col - 1)} style:top={px(preview.row - 1)} style:width={px(preview.span)} style:height={px(preview.rows)}></div>
        {/if}
        {#if !page.buttons.length}<p class="empty">{t('pdEmpty')}</p>{/if}
      </div>
    {/if}
    {#if msg}<div class="msg" role="status">{msg}</div>{/if}
  </section>

  <aside class="inspect" aria-label={t('editButton')}>
    {#if sel && selected !== null}
      <h3>{sel.show ? t(`show_${sel.show}`) : t('editButton')}</h3>
      {#if !sel.show}
      <label>{t('label')} <input bind:value={sel.label} maxlength="40" /></label>
      <div class="field">
        <span class="lbl">{t('pdIcon')}</span>
        <input
          class="iconin"
          value={sel.icon?.startsWith('ic:') ? '' : (sel.icon ?? '')}
          oninput={(e) => setIcon((e.currentTarget as HTMLInputElement).value)}
          placeholder={t('pdIconHint')}
          aria-label={t('pdIcon')}
        />
        <div class="icons">
          <button class:cur={!sel.icon} onclick={() => (sel!.icon = undefined)}>{t('pdNone')}</button>
          {#each GLYPH_NAMES as g (g)}
            <button class:cur={sel.icon === `ic:${g}`} onclick={() => (sel!.icon = `ic:${g}`)} aria-label={g} title={g}><Glyph name={g} size="20" /></button>
          {/each}
        </div>
      </div>
      <div class="field">
        <span class="lbl">{t('pdColor')}</span>
        <div class="colors">
          <button class="none" class:cur={!sel.color} onclick={() => (sel!.color = undefined)}>{t('pdNone')}</button>
          {#each COLORS as c (c)}
            <button class="sw" class:cur={sel.color === c} style:--sw={c} onclick={() => (sel!.color = c)} aria-label={c}></button>
          {/each}
          <input type="color" value={sel.color ?? '#ff9a2e'} oninput={(e) => (sel!.color = (e.currentTarget as HTMLInputElement).value)} aria-label={t('pdColor')} />
        </div>
      </div>
      {/if}
      <div class="field">
        <span class="lbl">{t('pdSize')}</span>
        <div class="steps">
          <span>{t('width')}</span>
          <button onclick={() => step(-1, 0)} aria-label="−">−</button><b>{sel.span}</b><button onclick={() => step(1, 0)} aria-label="+">+</button>
          <span>{t('height')}</span>
          <button onclick={() => step(0, -1)} aria-label="−">−</button><b>{sel.rows}</b><button onclick={() => step(0, 1)} aria-label="+">+</button>
        </div>
      </div>
      {#if sel.show}<p class="hint">{t('pdShowsHint')}</p>{:else}
      <div class="field">
        <span class="lbl">{t('pdFunction')}</span>
        <p class="fn">{cur?.label ?? sel.action ?? t('pdKeyOnly')} · <kbd>{sel.direct ? t('directOnly') : sel.key}</kbd>{#if sel.then?.length} · {t('macroBadge')} {sel.then.length + 1}{/if}</p>
        <button onclick={() => (showMore = true)}>{t('pdMore')}</button>
      </div>
      {/if}
      <button class="danger" onclick={removeSelected}>{t('delete')}</button>
    {:else}
      <h3>{t('pdProps')}</h3>
      <p class="hint">{t('pdNoSelection')}</p>
    {/if}
  </aside>

  <footer class="bottom">
    <span class="hint">{t('pdFooter', { n: String(page.buttons.length) })}</span>
    <span class="spacer"></span>
    <button onclick={oncancel}>{t('discard')}</button>
    <button class="primary" onclick={onsave} disabled={saving}>{saving ? t('saving') : t('save')}</button>
  </footer>

  {#if drag?.active && drag.kind === 'new' && drag.item}
    <div class="flying" style:left="{drag.x}px" style:top="{drag.y}px">{drag.item.label}</div>
  {/if}
</div>

{#if showMore && sel && selected !== null}
  <Lazy
    load={lazy.buttonEditor}
    button={sel}
    {actions}
    onclose={() => {
      showMore = false;
      if (sel) {
        sel.span = clamp(sel.span, 1, cols);
        sel.rows = clamp(sel.rows, 1, rows);
      }
    }}
    ondelete={() => removeSelected()}
  />
{/if}
{#if showSettings}
  <LayoutSettings {layout} {detected} {canDelete} {oncopy} {onshare} {ondelete} onclose={() => (showSettings = false)} />
{/if}
{#if showPresets}
  <PresetDialog {api} {layout} {onrestore} onclose={() => (showPresets = false)} />
{/if}

<style>
  .designer {
    position: fixed;
    inset: 0;
    z-index: 25;
    display: grid;
    grid-template-columns: minmax(210px, 270px) minmax(0, 1fr) minmax(220px, 280px);
    grid-template-rows: auto minmax(0, 1fr) auto;
    grid-template-areas:
      'top top top'
      'kit area inspect'
      'bottom bottom bottom';
    background: var(--bg);
    animation: fade-in 220ms var(--ease);
    font-size: 0.85rem;
  }
  .designer.dragging {
    cursor: grabbing;
    user-select: none;
  }
  .top {
    grid-area: top;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 14px;
    padding: 10px 16px;
    border-bottom: 0.5px solid var(--separator);
    background: var(--card);
  }
  .top h2 {
    margin: 0;
    font-size: 1.05rem;
  }
  .bottom {
    grid-area: bottom;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 16px;
    border-top: 0.5px solid var(--separator);
    background: var(--card);
  }
  .spacer {
    flex: 1;
  }
  .top .inl {
    flex-direction: row;
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--label-2);
  }
  .tabs button {
    padding-inline: 7px;
    font-size: 0.78rem;
  }
  .whole {
    width: 100%;
    margin-bottom: 8px;
  }
  .inl.chk {
    cursor: pointer;
  }
  .inl.chk input {
    width: auto;
  }
  .foot {
    font-size: 0.68rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--accent);
    margin-right: 4px;
  }
  .inl input {
    width: 11em;
    padding: 6px 10px;
  }
  .pages,
  .seg {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 3px;
    border-radius: 999px;
    background: var(--fill);
  }
  .pages button,
  .seg button {
    border-radius: 999px;
    background: transparent;
    padding: 6px 14px;
    color: var(--label-2);
  }
  .pages button.cur,
  .seg button.cur {
    background: color-mix(in srgb, var(--surface) 90%, var(--text) 10%);
    color: var(--text);
    font-weight: 600;
  }
  .seg .lbl {
    padding: 0 8px 0 10px;
    color: var(--label-2);
  }
  .kit,
  .inspect {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    overflow-y: auto;
    min-height: 0;
    background: var(--card);
  }
  .kit {
    grid-area: kit;
    border-right: 0.5px solid var(--separator);
  }
  .inspect {
    grid-area: inspect;
    border-left: 0.5px solid var(--separator);
  }
  h3 {
    margin: 0;
    font-size: 0.8rem;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--label-2);
  }
  .auto {
    display: inline-flex;
    align-items: center;
    padding: 0 10px;
    border-radius: 8px;
    border: 1px dashed var(--separator);
    color: var(--label-2);
    font-size: 0.78rem;
    cursor: help;
  }
  .tabs {
    align-self: stretch;
  }
  .tabs button {
    flex: 1;
    padding-inline: 6px;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    /* Nicht schrumpfen, sonst läuft die Liste in den Hinweis darunter. Gescrollt wird der ganze Baukasten. */
    flex: none;
  }
  .chip {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 9px 10px;
    border-radius: var(--r-sm);
    background: var(--fill);
    cursor: grab;
    touch-action: none;
    user-select: none;
    min-width: 0;
  }
  .chip:hover {
    background: var(--fill-2);
  }
  .chip .n {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }
  .chip small {
    color: var(--label-3);
    font-size: 0.75rem;
    white-space: nowrap;
    max-width: 7em;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .chip.blank {
    justify-content: center;
    background: var(--tint);
    color: var(--accent);
    font-weight: 600;
  }
  kbd {
    font-family: var(--font-mono);
    font-size: 0.75rem;
    color: var(--label-2);
  }
  details summary {
    cursor: pointer;
    font-weight: 600;
    color: var(--label-2);
    padding: 4px 0;
  }
  details {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .area {
    grid-area: area;
    position: relative;
    display: grid;
    place-items: center;
    min-height: 0;
    min-width: 0;
    padding: 14px;
    overflow: hidden;
  }
  .canvas {
    position: relative;
    flex: none;
    border-radius: 6px;
    background-color: color-mix(in srgb, var(--bg) 60%, black);
    background-image:
      linear-gradient(to right, var(--separator) 1px, transparent 1px),
      linear-gradient(to bottom, var(--separator) 1px, transparent 1px);
    background-size: var(--c) var(--c);
    box-shadow:
      0 0 0 6px color-mix(in srgb, var(--text) 12%, transparent),
      0 18px 50px rgb(0 0 0 / 0.5);
    touch-action: none;
  }
  .empty {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    margin: 0;
    padding: 0 12%;
    text-align: center;
    color: var(--label-2);
    pointer-events: none;
  }
  .item {
    position: absolute;
    padding: 2px;
    cursor: grab;
    touch-action: none;
    display: grid;
  }
  .item :global(.btn) {
    pointer-events: none;
  }
  .item.sel :global(.btn) {
    box-shadow:
      0 0 0 2px var(--accent),
      0 0 14px color-mix(in srgb, var(--accent) 50%, transparent);
  }
  .item.moving {
    z-index: 5;
    opacity: 0.9;
    filter: drop-shadow(0 10px 18px rgb(0 0 0 / 0.5));
    cursor: grabbing;
  }
  .handle {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 18px;
    height: 18px;
    border-right: 3px solid var(--accent);
    border-bottom: 3px solid var(--accent);
    border-bottom-right-radius: 6px;
    cursor: nwse-resize;
    touch-action: none;
  }
  .ghost {
    position: absolute;
    z-index: 4;
    border-radius: 8px;
    border: 2px dashed var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    pointer-events: none;
  }
  .ghost.bad {
    border-color: var(--red);
    background: color-mix(in srgb, var(--red) 18%, transparent);
  }
  .flying {
    position: fixed;
    z-index: 70;
    transform: translate(-50%, -50%);
    padding: 8px 14px;
    border-radius: var(--r-sm);
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 700;
    pointer-events: none;
    box-shadow: 0 10px 28px rgb(0 0 0 / 0.5);
    max-width: 240px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .msg {
    position: absolute;
    bottom: 18px;
    left: 50%;
    transform: translateX(-50%);
    padding: 8px 16px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--surface) 85%, transparent);
    box-shadow: var(--shadow-sheet);
    font-weight: 500;
  }
  /* Inspektor */
  label,
  .field {
    display: flex;
    flex-direction: column;
    gap: 5px;
    color: var(--label-2);
  }
  .inspect input:not([type='color']) {
    padding: 7px 10px;
  }
  .lbl {
    color: var(--label-2);
  }
  .iconin {
    font-size: 1.1rem;
  }
  .icons,
  .colors {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    align-items: center;
  }
  .icons {
    max-height: 190px;
    overflow-y: auto;
  }
  .icons button {
    min-width: 34px;
    height: 34px;
    padding: 5px 6px;
    background: var(--fill);
    border-radius: var(--r-sm);
    font-size: 1.05rem;
    display: grid;
    place-items: center;
    color: var(--text);
  }
  .icons button:first-child,
  .colors .none {
    font-size: 0.8rem;
    padding-inline: 10px;
  }
  .icons button.cur,
  .colors button.cur {
    box-shadow: 0 0 0 2px var(--accent);
    color: var(--text);
  }
  .colors .none {
    background: var(--fill);
    border-radius: 999px;
    padding: 6px 12px;
  }
  .colors .sw {
    width: 24px;
    height: 24px;
    padding: 0;
    border-radius: 50%;
    background: var(--sw);
  }
  .colors input[type='color'] {
    width: 30px;
    height: 30px;
  }
  .steps {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }
  .steps button {
    width: 26px;
    padding: 4px 0;
    background: var(--fill);
    border-radius: 8px;
  }
  .steps b {
    min-width: 1.4em;
    text-align: center;
    color: var(--text);
  }
  .steps span {
    margin-left: 2px;
  }
  .steps {
    gap: 4px;
  }
  .fn {
    margin: 0;
    color: var(--text);
    overflow-wrap: anywhere;
  }
  @media (max-width: 1100px) {
    .designer {
      grid-template-columns: 200px minmax(0, 1fr) 210px;
    }
  }
</style>
