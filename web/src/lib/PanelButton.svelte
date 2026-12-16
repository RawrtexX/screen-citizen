<script lang="ts">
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
    navigator.vibrate?.(12);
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
  style:--btn-accent={button.color ?? 'var(--accent)'}
  onpointerdown={down}
  onpointerup={up}
  onpointercancel={up}
  oncontextmenu={(e) => e.preventDefault()}
  title={button.key}
>
  <span class="label">{button.label}</span>
  <span class="key">{button.key}{button.mode === 'hold' ? ` · ${t('hold')}` : ''}{button.mode === 'long' ? ` · ${t('long')}` : ''}</span>
</button>

<style>
  .btn {
    position: relative;
    min-height: 84px;
    padding: 10px;
    border: 2px solid color-mix(in srgb, var(--btn-accent) 45%, transparent);
    border-radius: var(--radius);
    background:
      linear-gradient(180deg, color-mix(in srgb, var(--btn-accent) 12%, transparent), transparent 70%),
      var(--surface);
    box-shadow: inset 0 1px 0 color-mix(in srgb, var(--text) 8%, transparent), 0 2px 6px #0004;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    touch-action: none;
    cursor: pointer;
    transition: transform 60ms, background 60ms, box-shadow 120ms;
  }
  .label {
    font-size: clamp(0.85rem, 2.2vw, 1.05rem);
    overflow-wrap: anywhere;
    hyphens: auto;
    line-height: 1.15;
    max-width: 100%;
    font-weight: 600;
    text-align: center;
    letter-spacing: 0.02em;
  }
  .key {
    font-size: 0.72rem;
    opacity: 0.55;
    font-family: ui-monospace, 'SF Mono', Consolas, monospace;
    letter-spacing: 0.03em;
  }
  .btn::after {
    content: '';
    position: absolute;
    inset: 0;
    background: radial-gradient(circle at center, color-mix(in srgb, var(--btn-accent) 45%, transparent), transparent 70%);
    opacity: 0;
    transition: opacity 250ms;
    pointer-events: none;
  }
  .btn.pressed::after {
    opacity: 1;
    transition: opacity 0ms;
  }
  .btn.active::before {
    content: '';
    position: absolute;
    top: 8px;
    right: 8px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--btn-accent);
    box-shadow: 0 0 8px var(--btn-accent);
  }
  .btn.active {
    border-color: var(--btn-accent);
    box-shadow: 0 0 14px color-mix(in srgb, var(--btn-accent) 45%, transparent),
      inset 0 0 18px color-mix(in srgb, var(--btn-accent) 22%, transparent);
  }
  .btn.active .label {
    color: var(--btn-accent);
  }
  .btn.pressed {
    transform: scale(0.96);
    background: color-mix(in srgb, var(--btn-accent) 30%, var(--surface));
  }
</style>
