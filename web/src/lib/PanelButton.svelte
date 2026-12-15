<script lang="ts">
  import { feedback } from './prefs.svelte';
  import type { Button } from './types';
  import { t } from './i18n.svelte';

  let {
    button,
    active = false,
    onpress,
    onrelease,
  }: {
    button: Button;
    active?: boolean;
    onpress: () => void;
    onrelease: () => void;
  } = $props();

  let pressed = $state(false);

  function down(e: PointerEvent) {
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    pressed = true;
    feedback();
    onpress();
  }

  function up() {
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
  class:colored={!!button.color}
  style:--btn-accent={button.color ?? 'var(--accent)'}
  onpointerdown={down}
  onpointerup={up}
  onpointercancel={up}
  oncontextmenu={(e) => e.preventDefault()}
  title={button.key}
>
  <span class="label">{button.label}</span>
  <span class="key">{button.key}{button.mode === 'hold' ? ` · ${t('hold')}` : ''}{button.mode === 'long' ? ` · ${t('long')}` : ''}{button.then?.length ? ` · ${t('macroBadge')} ${button.then.length + 1}` : ''}</span>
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
    touch-action: none;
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
    font-size: 0.68rem;
    color: var(--label-3);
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
</style>
