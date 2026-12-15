// Welche Art Gerät schaut gerade auf das Panel? Das Handy (auch quer) bekommt die Handy-Oberfläche.

const query = '(max-width: 640px), (pointer: coarse) and (max-height: 500px)';
const mq = typeof matchMedia === 'undefined' ? null : matchMedia(query);

export const view = $state({
  phone: mq?.matches ?? false,
  /** Quer: breiter als hoch. */
  landscape: typeof innerWidth === 'undefined' ? true : innerWidth > innerHeight,
});

if (mq) {
  mq.addEventListener('change', () => (view.phone = mq.matches));
  addEventListener('resize', () => (view.landscape = innerWidth > innerHeight));
}
