// Eigenes Symbol-Set für Knöpfe, im Stil der Oberfläche: Linien, runde Enden, 24 × 24.
// Selbst gezeichnet für Screen Citizen (GPL-3.0-or-later), keine fremden Grafiken.
// Im Layout als `ic:<name>` gespeichert (siehe Button.icon).

export const GLYPHS: Record<string, string> = {
  power: '<path d="M12 3v8"/><path d="M7 6.3a8 8 0 1 0 10 0"/>',
  shield: '<path d="M12 3l7 3v6c0 4.2-3 7.3-7 9-4-1.7-7-4.8-7-9V6z"/><path d="M12 7v10"/>',
  weapons: '<circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="2"/><path d="M12 2v4M12 18v4M2 12h4M18 12h4"/>',
  thrusters: '<path d="M12 3c3 4 5 6.5 5 10a5 5 0 0 1-10 0c0-2 .8-3.3 2-4.5 0 2 1 3 2 3 0-3-1-5.5 1-8.5z"/>',
  quantum: '<circle cx="12" cy="12" r="2.5"/><ellipse cx="12" cy="12" rx="9" ry="4"/><ellipse cx="12" cy="12" rx="9" ry="4" transform="rotate(60 12 12)"/><ellipse cx="12" cy="12" rx="9" ry="4" transform="rotate(-60 12 12)"/>',
  coolers: '<path d="M12 2v20M3.3 7l17.4 10M3.3 17L20.7 7"/><path d="M9 4l3 2 3-2M9 20l3-2 3 2"/>',
  ship: '<path d="M12 2l3 7 6 4-6 1-3 8-3-8-6-1 6-4z"/>',
  'landing-gear': '<path d="M12 3v10"/><path d="M12 13l-5 4M12 13l5 4"/><circle cx="6" cy="19" r="2"/><circle cx="18" cy="19" r="2"/>',
  takeoff: '<path d="M12 16V4M7 9l5-5 5 5"/><path d="M4 21h16"/>',
  landing: '<path d="M12 4v12M7 11l5 5 5-5"/><path d="M4 21h16"/>',
  cruise: '<path d="M4 17a9 9 0 1 1 16 0"/><path d="M12 14l4-5"/><path d="M12 14h.01"/>',
  vtol: '<path d="M3 7h7M14 7h7M6.5 4v3M17.5 4v3"/><path d="M8 10h8l1 5H7z"/><path d="M12 15v4"/>',
  docking: '<path d="M12 3v8M9 8l3 3 3-3"/><rect x="5" y="14" width="14" height="6" rx="1.5"/>',
  decouple: '<path d="M10 14a4 4 0 0 1 0-5.5l2-2A4 4 0 0 1 17.5 12M14 10a4 4 0 0 1 0 5.5l-2 2A4 4 0 0 1 6.5 12"/><path d="M4 4l16 16"/>',
  lights: '<path d="M9 18h6M10 21h4"/><path d="M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0 0 12 3z"/>',
  flashlight: '<path d="M8 3h8l-1 5H9z"/><path d="M9 8v11a1 1 0 0 0 1 1h4a1 1 0 0 0 1-1V8"/><path d="M12 12v3"/>',
  radar: '<circle cx="12" cy="12" r="1.5"/><path d="M12 12l6-6"/><path d="M5.6 18.4a9 9 0 1 1 12.8 0"/><path d="M8.5 15.5a5 5 0 1 1 7 0"/>',
  tractor: '<path d="M7 3v8a5 5 0 0 0 10 0V3"/><path d="M7 7h3M14 7h3"/><path d="M12 19v3M9 21l3 1 3-1"/>',
  mining: '<path d="M4 10c1-4 5-7 9-6.5 3 .4 5.5 2.5 7 5.5"/><path d="M4 10c3-1.5 9-1.5 16-.5"/><path d="M12 9.5V21"/>',
  cargo: '<path d="M3 7.5L12 3l9 4.5v9L12 21l-9-4.5z"/><path d="M3 7.5l9 4.5 9-4.5M12 12v9"/>',
  lock: '<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
  unlock: '<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V8a4 4 0 0 1 7.5-2"/>',
  door: '<path d="M6 21V4h12v17"/><path d="M4 21h16"/><path d="M14 12.5h.01"/>',
  fuel: '<path d="M4 21V5a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v16"/><path d="M3 21h12"/><path d="M6.5 8h5"/><path d="M14 9h2.5a1.5 1.5 0 0 1 1.5 1.5V16a1.5 1.5 0 0 0 3 0V8l-3-3"/>',
  tools: '<path d="M14.5 5.5a4 4 0 0 0-4.8 5.2L3.5 17l3.5 3.5 6.3-6.2a4 4 0 0 0 5.2-4.8l-2.5 2.5-2.4-.6-.6-2.4z"/>',
  eject: '<path d="M12 4l8 10H4z"/><path d="M5 18h14"/>',
  seat: '<path d="M7 3v10a2 2 0 0 0 2 2h8"/><path d="M7 15v6M17 15v6M9 8h4"/>',
  eye: '<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>',
  camera: '<path d="M4 8h3l2-3h6l2 3h3v11H4z"/><circle cx="12" cy="13" r="3.5"/>',
  mic: '<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3"/>',
  comms: '<path d="M12 12v9"/><circle cx="12" cy="10" r="2"/><path d="M7.5 5.5a6.4 6.4 0 0 0 0 9M16.5 5.5a6.4 6.4 0 0 1 0 9M4.5 3a10.5 10.5 0 0 0 0 14M19.5 3a10.5 10.5 0 0 1 0 14"/>',
  map: '<path d="M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z"/><path d="M9 4v14M15 6v14"/>',
  compass: '<circle cx="12" cy="12" r="9"/><path d="M15.5 8.5l-2 5-5 2 2-5z"/>',
  target: '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="5"/><path d="M12 12h.01"/>',
  lockon: '<path d="M4 8V4h4M16 4h4v4M20 16v4h-4M8 20H4v-4"/><circle cx="12" cy="12" r="2"/>',
  missile: '<path d="M20 4c-6 0-10 3-12 8l4 4c5-2 8-6 8-12z"/><path d="M8 12l-4 1 3 3M12 16l-1 4-3-3"/><path d="M15 9h.01"/>',
  ammo: '<path d="M9 21V10a3 3 0 0 1 6 0v11z"/><path d="M9 17h6"/>',
  turret: '<circle cx="12" cy="14" r="5"/><path d="M12 9V3M10 3h4"/><path d="M5 21h14"/>',
  settings: '<circle cx="12" cy="12" r="3"/><path d="M12 2.5v2.2M12 19.3v2.2M4.6 4.6l1.6 1.6M17.8 17.8l1.6 1.6M2.5 12h2.2M19.3 12h2.2M4.6 19.4l1.6-1.6M17.8 6.2l1.6-1.6"/><circle cx="12" cy="12" r="6.5"/>',
  battery: '<rect x="3" y="7" width="16" height="10" rx="2"/><path d="M21 11v2M7 10v4M11 10v4"/>',
  timer: '<circle cx="12" cy="13" r="8"/><path d="M12 9v4l2.5 2.5"/><path d="M9 2h6"/>',
  bell: '<path d="M6 16v-5a6 6 0 0 1 12 0v5l2 2H4z"/><path d="M10 21h4"/>',
  play: '<path d="M7 4l13 8-13 8z"/>',
  pause: '<path d="M8 4v16M16 4v16"/>',
  stop: '<rect x="5" y="5" width="14" height="14" rx="2"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  minus: '<path d="M5 12h14"/>',
  check: '<path d="M5 12.5l4.5 4.5L19 7"/>',
  close: '<path d="M6 6l12 12M18 6L6 18"/>',
  refresh: '<path d="M4 4v6h6"/><path d="M5.5 15a7 7 0 1 0 1.6-7.3L4 10"/>',
  'arrow-up': '<path d="M12 20V5M6 11l6-6 6 6"/>',
  'arrow-down': '<path d="M12 4v15M6 13l6 6 6-6"/>',
  'arrow-left': '<path d="M20 12H5M11 6l-6 6 6 6"/>',
  'arrow-right': '<path d="M4 12h15M13 6l6 6-6 6"/>',
  star: '<path d="M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z"/>',
  flag: '<path d="M5 21V4M5 4h11l-2 4 2 4H5"/>',
  medical: '<path d="M12 20s-7-4.5-7-10a4 4 0 0 1 7-2.5A4 4 0 0 1 19 10c0 5.5-7 10-7 10z"/><path d="M12 9v4M10 11h4"/>',
  person: '<circle cx="12" cy="7" r="3.5"/><path d="M5 21c0-4 3-7 7-7s7 3 7 7"/>',
  vehicle: '<path d="M3 15l2-6h14l2 6v3H3z"/><circle cx="7.5" cy="18" r="2"/><circle cx="16.5" cy="18" r="2"/>',
  credits: '<circle cx="12" cy="12" r="9"/><path d="M14.5 9.5a3 3 0 0 0-5 1c0 3 5 1.5 5 4.5a3 3 0 0 1-5 1M12 6.5V8M12 16v1.5"/>',
  ore: '<path d="M6 4h12l3 5-9 12L3 9z"/><path d="M3 9h18M9 4l3 5 3-5M12 9v12"/>',
  bolt: '<path d="M13 2L4 14h7l-1 8 9-12h-7z"/>',
  menu: '<path d="M4 7h16M4 12h16M4 17h16"/>',
};

export const GLYPH_NAMES = Object.keys(GLYPHS);

/** Name aus einem Symbol-Wert `ic:<name>`; sonst null (dann ist es ein Emoji oder Text). */
export function glyphName(icon: string | undefined): string | null {
  if (!icon?.startsWith('ic:')) return null;
  const n = icon.slice(3);
  return n in GLYPHS ? n : null;
}

/** Passendes Symbol zu einer Funktion im Spiel, nach Stichwörtern in Beschriftung/Aktion. */
const HINTS: [RegExp, string][] = [
  [/landing.?(gear|system)|fahrwerk/, 'landing-gear'],
  [/auto.?land|request.?landing|landeerlaubnis|land/, 'landing'],
  [/take.?off|startklar|flight.?ready|ready/, 'takeoff'],
  [/decoupl|entkoppel|couple/, 'decouple'],
  [/quantum|qt|spulen/, 'quantum'],
  [/cruise|tempomat|speed|geschwindigkeit/, 'cruise'],
  [/vtol/, 'vtol'],
  [/dock|andock/, 'docking'],
  [/shield|schild/, 'shield'],
  [/weapon|waffe|gun|fire|feuer/, 'weapons'],
  [/missile|rakete/, 'missile'],
  [/turret|turm/, 'turret'],
  [/ammo|munition/, 'ammo'],
  [/target|ziel/, 'target'],
  [/scan|ping|radar/, 'radar'],
  [/power|energie|strom/, 'power'],
  [/cool|kühl/, 'coolers'],
  [/thrust|afterburn|boost|schub/, 'thrusters'],
  [/flashlight|taschenlampe|headlight|scheinwerfer/, 'flashlight'],
  [/light|licht|lamp/, 'lights'],
  [/mining|abbau|laser/, 'mining'],
  [/tractor|traktor/, 'tractor'],
  [/cargo|fracht|ladezone|loading/, 'cargo'],
  [/unlock|entriegel|aufschließ/, 'unlock'],
  [/lock|verriegel|abschließ/, 'lock'],
  [/door|tür|hatch|luke|exit|aussteigen/, 'door'],
  [/eject|schleudersitz/, 'eject'],
  [/seat|sitz/, 'seat'],
  [/fuel|treibstoff|tank/, 'fuel'],
  [/repair|reparatur|salvage|bergung/, 'tools'],
  [/look|sicht|camera|kamera|view|ansicht/, 'eye'],
  [/mic|voice|comms|funk|chat/, 'comms'],
  [/map|karte/, 'map'],
  [/nav|route|compass|kompass/, 'compass'],
  [/med|heal|heil|gesund/, 'medical'],
  [/vehicle|fahrzeug/, 'vehicle'],
  [/timer|stoppuhr/, 'timer'],
  [/reset|zurücksetzen/, 'refresh'],
];

export function suggestGlyph(...texts: (string | undefined)[]): string | undefined {
  const hay = texts.filter(Boolean).join(' ').toLowerCase();
  for (const [re, name] of HINTS) if (re.test(hay)) return `ic:${name}`;
  return undefined;
}
