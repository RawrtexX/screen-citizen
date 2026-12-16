<script lang="ts">
  // Handy und Tablet: nur die Oberfläche, die am PC gestaltet wurde, plus ein Vollbild-Knopf.
  // Hier wird nichts bearbeitet und nichts ausgewählt: Layout und Oberfläche kommen vom PC.
  import { Api, Connection, resolveToken, themeVars, type ConnectionState } from './lib/api';
  import type { Button, GameState, Layout, LayoutSummary } from './lib/types';
  import PhonePanel from './lib/PhonePanel.svelte';
  import { lang, t } from './lib/i18n.svelte';
  import { phoneOf, phoneSlides, withFoot, POWER_SLIDE } from './lib/phone';
  import { view } from './lib/viewport.svelte';
  import { findShip, powerFor } from './lib/ships';
  import { effectiveTheme } from './lib/mfd';
  import { applyWakeLock, feedback } from './lib/prefs.svelte';
  import { shipClassOf } from './lib/game';

  const token = resolveToken(location.search, localStorage);
  // Schlüssel nicht sichtbar in der Adresszeile stehen lassen.
  if (location.search.includes('token=')) history.replaceState(null, '', location.pathname);
  const api = token ? new Api(token) : null;

  let layout = $state<Layout | null>(null);
  /** Das „Zu Fuß“-Layout: liefert die Zu-Fuß-Seite, wenn das gezeigte Layout keine eigene hat. */
  let footLayout = $state<Layout | null>(null);
  let conn = $state<ConnectionState>('connecting');
  let toast = $state<string | null>(null);
  let game = $state<GameState | null>(null);
  let phoneIdx = $state(Number(localStorage.getItem('sc-phone-page')) || 0);
  /** Optischer An/Aus-Zustand der Toggle-Knöpfe, je Layout. Der echte Zustand im Spiel ist unbekannt. */
  let toggles = $state<Record<string, boolean>>(JSON.parse(localStorage.getItem('sc-toggles') ?? '{}'));
  /** Erhöht sich beim Zurücksetzen: Energieanzeige lädt neu. */
  let resetCount = $state(0);

  let toastTimer: ReturnType<typeof setTimeout>;
  function notify(msg: string) {
    toast = msg;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = null), 3000);
  }

  // ---------- Layout vom PC ----------
  let layoutsRev: number | null = null;
  async function load() {
    if (!api) return;
    try {
      const list = await api.layouts();
      const ids = list.layouts.map((s: LayoutSummary) => s.id);
      const preferred = lang() === 'en' ? 'standard-en' : 'standard';
      const id = [list.active, layout?.id, localStorage.getItem('sc-layout'), preferred, 'standard', ids[0]].find((x) => x && ids.includes(x));
      if (id) {
        layout = await api.layout(id);
        localStorage.setItem('sc-layout', id);
        const feet = list.layouts.filter((s: LayoutSummary) => s.onFoot && s.id !== id);
        const footId = (feet.find((s: LayoutSummary) => s.lang === lang()) ?? feet.find((s: LayoutSummary) => !s.lang) ?? feet[0])?.id;
        footLayout = layout.onFoot || !footId ? null : await api.layout(footId);
      }
    } catch (e) {
      notify(`${t('layoutsFailed')}: ${e}`);
    }
  }
  function onLayouts(rev: number) {
    const changed = layoutsRev !== null && rev !== layoutsRev;
    layoutsRev = rev;
    if (changed) load();
  }

  // ---------- Spiel ----------
  const shipClass = $derived(shipClassOf(game?.ship));
  let lastEvent: string | null = null;
  const eventKey = (e: { time: string; kind: string; detail: string }) => `${e.time}|${e.kind}|${e.detail}`;
  function onGame(g: GameState) {
    const first = game === null;
    game = g;
    const fresh: string[] = [];
    for (const e of g.events) {
      if (eventKey(e) === lastEvent) break;
      fresh.push(e.kind);
    }
    lastEvent = g.events[0] ? eventKey(g.events[0]) : null;
    // Tod oder Schiff verloren: neues Schiff kommt mit Grundeinstellungen.
    if (!first && fresh.some((k) => k === 'death' || k === 'shipLost')) {
      for (const k of Object.keys(toggles)) delete toggles[k];
      localStorage.setItem('sc-toggles', JSON.stringify(toggles));
      for (const k of Object.keys(localStorage)) if (k.startsWith('sc-power/')) localStorage.removeItem(k);
      resetCount++;
      notify(t('autoResetDone'));
    }
  }

  const connection = token ? new Connection(token, (s) => (conn = s), notify, onGame, onLayouts) : null;

  function send(kind: 'down' | 'up', id: string): boolean {
    if (!layout) return false;
    if (!connection?.send(kind, ownerOf(id), id)) {
      if (kind === 'down') notify(t('noConnection'));
      return false;
    }
    return true;
  }
  function press(b: Button) {
    if (!send('down', b.id)) return;
    feedback(!!b.then?.length);
    if (b.toggle && layout) {
      const k = `${layout.id}/${b.id}`;
      toggles[k] = !toggles[k];
      localStorage.setItem('sc-toggles', JSON.stringify(toggles));
    }
  }
  function release(b: Button) {
    if (b.mode === 'hold') send('up', b.id);
  }
  const sendId = (id: string) => send('down', id);

  // ---------- Anzeige ----------
  const phone = $derived(layout ? withFoot(phoneOf(layout), layout, footLayout) : null);
  /** Knöpfe der Zu-Fuß-Seite aus dem „Zu Fuß“-Layout gehören diesem Layout, nicht dem gezeigten. */
  const footIds = $derived(new Set(phone?.pages.filter((p) => p.id.startsWith('foot-') && footLayout && !layout?.phone?.pages.some((q) => q.id === p.id)).flatMap((p) => p.buttons.map((b) => b.id)) ?? []));
  function ownerOf(id: string): string {
    return footLayout && footIds.has(id) ? footLayout.id : layout!.id;
  }
  const powerGroup = $derived(layout?.pages.flatMap((p) => p.groups).find((g) => g.power));
  const power = $derived(powerGroup?.power ? powerFor(powerGroup.power, findShip(shipClass) ?? findShip(layout?.ships?.[0])) : undefined);
  const themeShip = $derived.by(() => {
    const cls = shipClass ?? layout?.ships?.[0];
    return cls ? { cls, maker: findShip(cls)?.maker } : null;
  });
  const theme = $derived(layout ? effectiveTheme(layout.theme, themeShip) : null);
  $effect(() => {
    document.documentElement.setAttribute('style', theme ? themeVars(theme) : '');
    document.querySelector('meta[name=theme-color]')?.setAttribute('content', theme?.background ?? '#030609');
  });
  $effect(() => {
    if (phone) localStorage.setItem('sc-phone-page', String(phoneIdx));
  });

  // Schiff betreten oder verlassen: das Handy springt zur Schiffs- oder zur Zu-Fuß-Seite.
  let lastAboard: boolean | undefined;
  $effect(() => {
    const aboard = game ? !!game.ship : null;
    if (aboard === null || !phone || aboard === lastAboard) return;
    lastAboard = aboard;
    const slides = phoneSlides(phone.pages, !!power, '');
    const i = slides.findIndex((s) => (aboard ? !s.foot && s.id !== POWER_SLIDE : s.foot));
    if (i >= 0) phoneIdx = i;
  });

  // Vollbild (Android, Tablets). Als installierte App ist es ohnehin Vollbild.
  const standalone = matchMedia('(display-mode: fullscreen), (display-mode: standalone)').matches;
  const canFullscreen = !standalone && !!document.fullscreenEnabled;
  let isFullscreen = $state(!!document.fullscreenElement);
  document.addEventListener('fullscreenchange', () => (isFullscreen = !!document.fullscreenElement));
  function toggleFullscreen() {
    if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
    else document.documentElement.requestFullscreen({ navigationUI: 'hide' }).catch(() => {});
  }

  // Bildschirm anlassen (muss nach dem Zurückkehren zur Seite neu angefordert werden).
  $effect(() => {
    applyWakeLock(true);
    const again = () => applyWakeLock(true);
    document.addEventListener('visibilitychange', again);
    return () => document.removeEventListener('visibilitychange', again);
  });

  $effect(() => {
    load();
  });
</script>

{#if !token}
  <main class="empty">
    <h1>Screen Citizen</h1>
    <p>{t('noToken')}</p>
  </main>
{:else}
  <main class="play">
    {#if phone}
      <PhonePanel
        {phone}
        bind:index={phoneIdx}
        landscape={view.landscape}
        {conn}
        isActive={(b) => !!toggles[`${layout!.id}/${b.id}`]}
        onpress={press}
        onrelease={release}
        ontitle={notify}
        {power}
        powerKey={powerGroup && layout ? `sc-power/${layout.id}/${powerGroup.power!.id}` : ''}
        {sendId}
        {resetCount}
        onfullscreen={canFullscreen ? toggleFullscreen : undefined}
        {isFullscreen}
      />
    {/if}
  </main>
  {#if toast}<div class="toast" role="status">{toast}</div>{/if}
{/if}

<style>
  .play {
    display: flex;
    flex-direction: column;
    height: 100vh;
    height: 100dvh;
    overflow: hidden;
  }
  .empty {
    max-width: 480px;
    margin: 15vh auto;
    text-align: center;
  }
  .toast {
    position: fixed;
    top: max(10px, env(safe-area-inset-top));
    left: 50%;
    transform: translateX(-50%);
    z-index: 40;
    padding: 9px 18px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--surface) 80%, transparent);
    -webkit-backdrop-filter: blur(30px) saturate(180%);
    backdrop-filter: blur(30px) saturate(180%);
    box-shadow: var(--shadow-sheet);
    font-weight: 500;
    font-size: 0.9rem;
    white-space: nowrap;
    max-width: 92vw;
    overflow: hidden;
    text-overflow: ellipsis;
    pointer-events: none;
    animation: toast-in 420ms var(--spring);
  }
  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translate(-50%, -20px) scale(0.92);
    }
  }
</style>
