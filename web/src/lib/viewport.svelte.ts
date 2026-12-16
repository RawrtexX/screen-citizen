// Ausrichtung des Geräts: quer (breiter als hoch) oder hoch.

export const view = $state({
  landscape: typeof innerWidth === 'undefined' ? true : innerWidth > innerHeight,
});

if (typeof addEventListener !== 'undefined') {
  addEventListener('resize', () => (view.landscape = innerWidth > innerHeight));
}
