// Schrift automatisch verkleinern, bis Beschriftung und Symbol in den Knopf passen.
// Svelte-Aktion: `use:fitText={größte Schrift in px}`. Gesetzt wird die CSS-Variable `--fs`.

const MIN = 7;

export function fitText(node: HTMLElement, max: number | undefined) {
  let top = max ?? 14;
  let frame = 0;

  /** Passt alles hinein? Auch ein einzelnes Wort darf nicht breiter sein als der Knopf. */
  function fits(): boolean {
    if (node.scrollHeight > node.clientHeight + 1 || node.scrollWidth > node.clientWidth + 1) return false;
    const label = node.querySelector<HTMLElement>('.label');
    return !label || (label.scrollWidth <= label.clientWidth + 1 && label.scrollHeight <= label.clientHeight + 1);
  }

  function run() {
    if (!node.isConnected || node.clientWidth < 8 || node.clientHeight < 8) return;
    const set = (px: number) => node.style.setProperty('--fs', `${px}px`);
    /** Größte Schrift suchen, die noch passt (ganze Pixel). */
    const search = (): boolean => {
      set(top);
      if (fits()) return true;
      let lo = MIN;
      let hi = Math.floor(top) - 1;
      while (lo < hi) {
        const mid = Math.ceil((lo + hi) / 2);
        set(mid);
        if (fits()) lo = mid;
        else hi = mid - 1;
      }
      set(lo);
      return fits();
    };
    const label = node.querySelector<HTMLElement>('.label');
    const breakWords = (on: boolean) => {
      if (!label) return;
      label.style.overflowWrap = on ? 'anywhere' : '';
      label.style.hyphens = on ? 'auto' : '';
    };
    breakWords(false);
    if (search()) return;
    // Auch die kleinste Schrift reicht nicht (sehr langes Wort in schmalem Knopf):
    // Wörter dürfen jetzt mitten im Wort umbrechen.
    breakWords(true);
    search();
  }
  const later = () => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(run);
  };

  const resize = new ResizeObserver(later);
  resize.observe(node);
  // Beschriftung geändert (Gestalter) oder Schrift fertig geladen
  const edits = new MutationObserver(later);
  edits.observe(node, { childList: true, characterData: true, subtree: true });
  document.fonts?.ready.then(later);
  run();

  return {
    update(next: number | undefined) {
      top = next ?? 14;
      later();
    },
    destroy() {
      cancelAnimationFrame(frame);
      resize.disconnect();
      edits.disconnect();
    },
  };
}
