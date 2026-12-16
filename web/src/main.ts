import './fonts.css';
import { mount } from 'svelte';
import Desk from './Desk.svelte';
import Play from './Play.svelte';
import Overlay from './Overlay.svelte';
import './app.css';

// Stream-Overlay (OBS): eigener Nur-Lese-Schlüssel, wird nicht gespeichert.
const overlay = new URLSearchParams(location.search).get('overlay');
const target = document.getElementById('app')!;
if (overlay) {
  document.documentElement.classList.add('overlay');
  mount(Overlay, { target, props: { token: overlay } });
} else {
  // Die Desktop-App (Tauri-Fenster) öffnet die Adresse mit app=1: dort wird gestaltet.
  // Alle anderen Geräte (Handy, Tablet) bekommen nur die fertige Oberfläche.
  const params = new URLSearchParams(location.search);
  if (params.get('app') === '1') sessionStorage.setItem('sc-desktop', '1');
  const desktop = sessionStorage.getItem('sc-desktop') === '1';
  mount(desktop ? Desk : Play, { target });
}
