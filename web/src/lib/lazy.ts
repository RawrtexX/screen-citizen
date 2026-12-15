// Selten gebrauchte Ansichten als eigene Dateien. Jede Funktion lädt nur einmal.
function once<T>(f: () => Promise<T>): () => Promise<T> {
  let p: Promise<T> | undefined;
  return () => (p ??= f());
}

export const lazy = {
  settings: once(() => import('./SettingsDialog.svelte')),
  library: once(() => import('./LibraryDialog.svelte')),
  share: once(() => import('./ShareDialog.svelte')),
  keybinds: once(() => import('./KeybindDialog.svelte')),
  connect: once(() => import('./ConnectDialog.svelte')),
  welcome: once(() => import('./WelcomeDialog.svelte')),
  buttonEditor: once(() => import('./ButtonEditor.svelte')),
  powerEditor: once(() => import('./PowerEditor.svelte')),
  widgetEditor: once(() => import('./WidgetEditor.svelte')),
  phoneDesigner: once(() => import('./PhoneDesigner.svelte')),
  shipPicker: once(() => import('./ShipPicker.svelte')),
};

/** Nach dem Start im Leerlauf alles vorladen, damit Dialoge sofort aufgehen. */
export function preloadLazy(): void {
  const run = () => Object.values(lazy).forEach((f) => f().catch(() => {}));
  if ('requestIdleCallback' in window) requestIdleCallback(run, { timeout: 4000 });
  else setTimeout(run, 1500);
}
