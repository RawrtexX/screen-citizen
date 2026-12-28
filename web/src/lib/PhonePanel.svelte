<script lang="ts">
  import PanelButton from './PanelButton.svelte';
  import PowerPanel from './PowerPanel.svelte';
  import Icon from './Icon.svelte';
  import { t } from './i18n.svelte';
  import { tr } from './labels';
  import { fontFor, phoneRows, phoneSlides, portraitCells } from './phone';
  import DisplayTile from './DisplayTile.svelte';
  import type { Button, PhoneLayout, PowerModule, SdkLive } from './types';

  let {
    phone,
    index = $bindable(0),
    landscape,
    isActive,
    onpress,
    onrelease,
    conn = 'online',
    live = null,
    ontitle,
    power,
    powerKey = '',
    sendId = () => false,
    resetCount = 0,
    onfullscreen,
    isFullscreen = false,
  }: {
    phone: PhoneLayout;
    index?: number;
    landscape: boolean;
    isActive: (b: Button) => boolean;
    onpress: (b: Button) => void;
    onrelease: (b: Button) => void;
    conn?: string;
    /** Mit dem Spiel verbunden: Knöpfe zeigen den echten Zustand. */
    live?: SdkLive | null;
    /** Seitenname kurz einblenden, wenn die Seite wechselt. */
    ontitle?: (title: string) => void;
    /** Energieverteilung des Layouts: erscheint als Seite 2 und füllt die ganze Seite. */
    power?: PowerModule;
    powerKey?: string;
    sendId?: (buttonId: string) => boolean;
    /** Erhöht sich beim Zurücksetzen (Tod, neues Schiff): Energieanzeige lädt neu. */
    resetCount?: number;
    /** Vollbild-Knopf unten rechts; fehlt, wo das Gerät kein Vollbild kann. */
    onfullscreen?: () => void;
    isFullscreen?: boolean;
  } = $props();

  let w = $state(0);
  let h = $state(0);
  const GAP = 4;
  const slides = $derived(phoneSlides(phone.pages, !!power, t('power')));
  const slide = $derived(slides[Math.min(index, slides.length - 1)]);
  const page = $derived(slide?.page);
  const rows = $derived(phoneRows(phone.columns));

  /** Querformat: das ganze 16:9-Raster auf einmal. Hochformat: halbe Auflösung, von oben nach unten. */
  const fit = $derived(landscape || w >= h);
  const portrait = $derived(page && !fit ? portraitCells(page.buttons, phone.columns) : null);
  const cols = $derived(fit ? phone.columns : (portrait?.cols ?? phone.columns));
  function placeOf(i: number) {
    const b = page!.buttons[i];
    const c = fit ? { col: b.col ?? 1, row: b.row ?? 1, span: b.span, rows: b.rows } : portrait!.cells[i];
    return c;
  }

  /**
   * Der belegte Bereich der Seite: Leere Ränder um die Knöpfe werden abgeschnitten, damit die
   * Oberfläche den Bildschirm füllt (auch wenn am PC nur ein Teil des Rasters belegt wurde).
   */
  const box = $derived.by(() => {
    const list = page ? page.buttons.map((_, i) => placeOf(i)) : [];
    if (!list.length) return { c0: 1, r0: 1, nc: cols, nr: fit ? rows : 1 };
    const c0 = Math.min(...list.map((c) => c.col));
    const r0 = Math.min(...list.map((c) => c.row));
    return {
      c0,
      r0,
      nc: Math.max(...list.map((c) => c.col + c.span - 1)) - c0 + 1,
      nr: Math.max(...list.map((c) => c.row + c.rows - 1)) - r0 + 1,
    };
  });

  /**
   * Feldgröße: Der belegte Bereich füllt die Fläche. Die Felder dürfen dafür bis zu 1,5-mal so hoch
   * wie breit (oder umgekehrt) werden; danach bleiben seitlich oder oben und unten Ränder.
   * Hochformat: Breite nach Spalten, Höhe füllt den Bildschirm (bis 1,8-fach), sonst wird gescrollt.
   */
  const cells = $derived.by(() => {
    if (w <= 12 || h <= 12) return { w: 0, h: 0 };
    const byW = (w - 12 - GAP * (box.nc - 1)) / box.nc;
    const byH = (h - 12 - GAP * (box.nr - 1)) / box.nr;
    if (!fit) {
      const cw = Math.max(24, Math.floor(Math.min(byW, 240)));
      return { w: cw, h: Math.floor(Math.max(cw, Math.min(byH, cw * 1.8))) };
    }
    const base = Math.min(byW, byH);
    return { w: Math.max(12, Math.floor(Math.min(byW, base * 1.5))), h: Math.max(12, Math.floor(Math.min(byH, base * 1.5))) };
  });
  const cell = $derived(cells.w);
  const sizeW = (n: number) => n * cells.w + (n - 1) * GAP;
  const sizeH = (n: number) => n * cells.h + (n - 1) * GAP;

  // Wischen zum Seitenwechsel. Knöpfe lassen waagerechte Bewegungen durch (touch-action: pan-y).
  let touch: { x: number; y: number; t: number; skip: boolean } | null = null;
  let dir = $state(1);
  function go(delta: number) {
    const to = index + delta;
    if (to < 0 || to >= slides.length) return;
    dir = delta;
    index = to;
    ontitle?.(tr(slides[to].title));
  }
  function tstart(e: TouchEvent) {
    const t = e.touches[0];
    touch = e.touches.length === 1 ? { x: t.clientX, y: t.clientY, t: Date.now(), skip: !!(e.target as Element).closest('.hold-only') } : null;
  }
  function tend(e: TouchEvent) {
    if (!touch || touch.skip) return;
    const t = e.changedTouches[0];
    const dx = t.clientX - touch.x;
    const dy = t.clientY - touch.y;
    if (Math.abs(dx) > 50 && Math.abs(dx) > Math.abs(dy) * 1.6 && Date.now() - touch.t < 800) go(dx < 0 ? 1 : -1);
    touch = null;
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'ArrowRight') go(1);
    else if (e.key === 'ArrowLeft') go(-1);
  }
</script>

<svelte:window onkeydown={key} />

<div class="panel" ontouchstart={tstart} ontouchend={tend} role="presentation">
<div class="stage" class:fit bind:clientWidth={w} bind:clientHeight={h}>
  {#if slide && !page && power}
    {#key slide.id}
      <div class="powerpage" style:--dir={dir}>
        {#key resetCount}<PowerPanel module={power} storageKey={powerKey} send={sendId} on={live?.live ? live.readings.power : undefined} fill />{/key}
      </div>
    {/key}
  {:else if page && cell}
    {#key page.id}
      <div
        class="grid"
        style:--dir={dir}
        style:grid-template-columns="repeat({box.nc}, {cells.w}px)"
        style:grid-auto-rows="{cells.h}px"
        style:gap="{GAP}px"
      >
        {#each page.buttons as b, i (b.id)}
          {@const c = placeOf(i)}
          <div class="cell" style="grid-column:{c.col - box.c0 + 1} / span {c.span};grid-row:{c.row - box.r0 + 1} / span {c.rows}">
            {#if b.show}
              <DisplayTile kind={b.show} {live} />
            {:else}
              <PanelButton
                button={b}
                fs={fontFor(sizeW(c.span), sizeH(c.rows))}
                active={isActive(b)}
                onpress={() => onpress(b)}
                onrelease={() => onrelease(b)}
              />
            {/if}
          </div>
        {/each}
      </div>
    {/key}
  {/if}
</div>
  <div class="bar">
    <span class="link {conn}" title={conn}></span>
    {#if live?.live}<span class="live" title={t('sdkLive')}>LIVE</span>{/if}
    <div class="dots" role="tablist">
      {#if slides.length > 1}
        {#each slides as p, i (p.id)}
          <button role="tab" aria-selected={i === index} aria-label={tr(p.title)} title={tr(p.title)} class:on={i === index} onclick={() => go(i - index)}></button>
        {/each}
      {/if}
    </div>
    {#if onfullscreen}
      <button class="fs" onclick={onfullscreen} aria-label={isFullscreen ? t('fullscreenExit') : t('fullscreen')} title={isFullscreen ? t('fullscreenExit') : t('fullscreen')}>
        <Icon name={isFullscreen ? 'fullscreen-exit' : 'fullscreen'} size={18} />
      </button>
    {:else}<span class="fs"></span>{/if}
  </div>
</div>

<style>
  .panel {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
    min-width: 0;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding: 6px max(6px, env(safe-area-inset-right)) 6px max(6px, env(safe-area-inset-left));
    overflow-y: auto;
    overflow-x: hidden;
    overscroll-behavior: contain;
  }
  .stage.fit {
    align-items: center;
    overflow: hidden;
  }
  .grid {
    display: grid;
    animation: slide 260ms var(--ease) both;
  }
  .powerpage {
    align-self: stretch;
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    animation: slide 260ms var(--ease) both;
  }
  @keyframes slide {
    from {
      opacity: 0;
      transform: translateX(calc(var(--dir, 1) * 28px));
    }
  }
  .cell {
    display: grid;
    min-width: 0;
    min-height: 0;
  }
  .cell :global(.btn) {
    height: 100%;
    width: 100%;
  }
  .bar {
    flex: none;
    display: flex;
    align-items: center;
    padding: 0 max(8px, env(safe-area-inset-right)) max(0px, env(safe-area-inset-bottom)) max(8px, env(safe-area-inset-left));
    height: 32px;
  }
  .fs {
    width: 40px;
    height: 30px;
    padding: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--label-2);
    display: grid;
    place-items: center;
  }
  .dots {
    flex: 1;
    display: flex;
    justify-content: center;
    gap: 2px;
  }
  .link {
    width: 8px;
    height: 8px;
    margin: 0 16px;
    border-radius: 50%;
    background: var(--label-3);
  }
  /* Ohne eigene Breite, damit die Seitenpunkte in der Mitte bleiben. */
  .live {
    width: 0;
    margin: 0 8px 0 -8px;
    white-space: nowrap;
    font-size: 0.75rem;
    font-weight: 600;
    letter-spacing: 0.05em;
    color: var(--label-2);
  }
  .link.online {
    background: var(--green);
  }
  .link.offline {
    background: var(--red);
  }
  .link.connecting {
    background: var(--yellow);
  }
  .dots button {
    width: 10px;
    height: 10px;
    padding: 0;
    margin: 5px 6px;
    border-radius: 50%;
    background: var(--label-3);
  }
  .dots button.on {
    background: var(--accent);
    box-shadow: var(--glow);
  }
  @media (prefers-reduced-motion: reduce) {
    .grid {
      animation: none;
    }
  }
</style>
