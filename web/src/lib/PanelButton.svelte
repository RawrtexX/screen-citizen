<script lang="ts">
  import { feedback } from './prefs.svelte';
  import type { Button } from './types';
  import { t } from './i18n.svelte';
  import Glyph from './Glyph.svelte';
  import { glyphName } from './glyphs';

  let {
    button,
    active = false,
    compact = false,
    fs,
    onpress,
    onrelease,
  }: {
    button: Button;
    active?: boolean;
    /** Handy-Raster: keine Tasten-Anzeige, Schrift nach `fs` (Pixel). */
    compact?: boolean;
    fs?: number;
    onpress: () => void;
    onrelease: () => void;
  } = $props();

  let pressed = $state(false);
  // Bei Fingern auf Knöpfen ohne „Halten“ erst beim Loslassen auslösen: So kann man
  // auch auf einem Knopf ansetzen und scrollen, ohne versehentlich eine Taste zu senden.
  let waiting: { id: number; x: number; y: number } | null = null;
  const MOVE = 10;

  function fire() {
    feedback();
    onpress();
  }

  function down(e: PointerEvent) {
    if (e.button > 0) return;
    pressed = true;
    if (e.pointerType === 'touch' && button.mode !== 'hold') {
      waiting = { id: e.pointerId, x: e.clientX, y: e.clientY };
      return;
    }
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    fire();
  }

  function move(e: PointerEvent) {
    if (waiting?.id === e.pointerId && Math.hypot(e.clientX - waiting.x, e.clientY - waiting.y) > MOVE) cancel();
  }

  function up(e: PointerEvent) {
    if (!pressed) return;
    pressed = false;
    if (waiting) {
      const ok = waiting.id === e.pointerId;
      waiting = null;
      if (ok) {
        fire();
        onrelease();
      }
      return;
    }
    onrelease();
  }

  /** Der Browser hat das Scrollen übernommen (oder der Finger ist weggerutscht). */
  function cancel() {
    if (waiting) {
      waiting = null;
      pressed = false;
      return;
    }
    if (!pressed) return;
    pressed = false;
    onrelease();
  }
</script>

<button
  class="btn"
  class:pressed
  class:active
  class:hold={button.mode !== 'tap'}
  class:hold-only={button.mode === 'hold'}
  class:colored={!!button.color}
  class:compact
  class:iconly={!!button.icon && !button.label}
  style:--fs={fs ? `${fs}px` : null}
  style:--btn-accent={button.color ?? 'var(--accent)'}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={cancel}
  oncontextmenu={(e) => e.preventDefault()}
  title={button.key}
>
  {#if button.icon}
    {@const g = glyphName(button.icon)}
    <span class="glyph" class:svg={!!g} aria-hidden="true">{#if g}<Glyph name={g} />{:else}{button.icon}{/if}</span>
  {/if}
  {#if button.label}<span class="label">{button.label}</span>{/if}
  {#if !compact}<span class="key">{button.key}{button.mode === 'hold' ? ` · ${t('hold')}` : ''}{button.mode === 'long' ? ` · ${t('long')}` : ''}{button.then?.length ? ` · ${t('macroBadge')} ${button.then.length + 1}` : ''}</span>{/if}
</button>

<style>
  .btn {
    position: relative;
    min-height: 84px;
    padding: 12px 10px;
    border-radius: var(--radius);
    color: var(--text);
    background:
      linear-gradient(180deg, color-mix(in srgb, var(--text) 5%, transparent), transparent 60%),
      var(--card);
    box-shadow:
      inset 0 0.5px 0 color-mix(in srgb, var(--text) 16%, transparent),
      inset 0 0 0 0.5px var(--separator),
      0 1px 2px rgb(0 0 0 / 0.35);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 7px;
    /* Senkrecht scrollen erlaubt; Halten-Knöpfe sperren es (siehe unten). */
    touch-action: pan-y;
    transition:
      transform 320ms var(--spring),
      background-color 200ms var(--ease),
      box-shadow 260ms var(--ease);
  }
  @media (hover: hover) {
    .btn:hover:not(:disabled) {
      background:
        linear-gradient(180deg, color-mix(in srgb, var(--text) 8%, transparent), transparent 60%),
        var(--card);
    }
  }
  /* Eigene Knopffarbe: feiner Leuchtstreifen oben, wie eine MFD-Markierung. */
  .btn.colored::before {
    content: '';
    position: absolute;
    top: 0;
    left: 22%;
    right: 22%;
    height: 2px;
    border-radius: 0 0 2px 2px;
    background: var(--btn-accent);
    box-shadow: 0 0 10px var(--btn-accent);
    opacity: 0.85;
  }
  .label {
    font-size: clamp(0.88rem, 2.2vw, 1.05rem);
    overflow-wrap: anywhere;
    hyphens: auto;
    line-height: 1.15;
    max-width: 100%;
    font-weight: 600;
    text-align: center;
    letter-spacing: -0.01em;
    transition: color 200ms var(--ease);
  }
  .key {
    font-size: 0.75rem;
    color: var(--label-2);
    font-family: var(--font-mono);
    letter-spacing: 0.02em;
    padding: 2px 7px;
    border-radius: 6px;
    background: var(--fill);
  }
  /* Druck: Licht in der Knopffarbe von der Mitte aus. */
  .btn::after {
    content: '';
    position: absolute;
    inset: 0;
    background: radial-gradient(120% 90% at center, color-mix(in srgb, var(--btn-accent) 40%, transparent), transparent 70%);
    opacity: 0;
    transition: opacity 420ms var(--ease);
    pointer-events: none;
  }
  .btn.pressed::after {
    opacity: 1;
    transition: opacity 0ms;
  }
  .btn.pressed {
    transform: scale(0.96);
    transition: transform 80ms var(--ease);
  }
  /* Eingeschaltet (Toggle): getönte Fläche, Ring und Statuslicht. */
  .btn.active {
    background:
      linear-gradient(180deg, color-mix(in srgb, var(--btn-accent) 24%, transparent), color-mix(in srgb, var(--btn-accent) 10%, transparent)),
      var(--card);
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--btn-accent) 65%, transparent),
      0 0 22px color-mix(in srgb, var(--btn-accent) 28%, transparent);
  }
  .btn.active .label {
    color: color-mix(in srgb, var(--btn-accent) 70%, white);
  }
  .btn.active .key {
    color: color-mix(in srgb, var(--btn-accent) 80%, white);
    background: color-mix(in srgb, var(--btn-accent) 18%, transparent);
  }
  .btn.active::before {
    content: '';
    position: absolute;
    top: 10px;
    right: 10px;
    left: auto;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--btn-accent);
    box-shadow: 0 0 8px var(--btn-accent);
    opacity: 1;
  }
  .btn.hold-only {
    touch-action: none;
  }
  .glyph {
    font-size: 1.7em;
    line-height: 1;
    display: inline-flex;
  }
  .glyph.svg {
    color: var(--btn-accent);
  }
  /* Handy-Raster: Schrift und Symbol wachsen und schrumpfen mit dem Knopf. */
  .btn.compact {
    min-height: 0;
    padding: 2px;
    gap: 0.15em;
    font-size: var(--fs, 14px);
  }
  .compact .label {
    font-size: 1em;
    line-height: 1.1;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    overflow: hidden;
    overflow-wrap: break-word;
    hyphens: auto;
    min-width: 0;
  }
  .compact .glyph {
    font-size: 1.6em;
  }
  .compact.iconly .glyph {
    font-size: 2.1em;
  }
  .compact.colored::before {
    left: 14%;
    right: 14%;
    height: 2px;
  }
  .compact.active::before {
    top: 4px;
    right: 4px;
    width: 5px;
    height: 5px;
    left: auto;
  }
</style>
