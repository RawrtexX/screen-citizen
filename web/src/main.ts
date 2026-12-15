import '@fontsource-variable/inter';
import { mount } from 'svelte';
import App from './App.svelte';
import Overlay from './Overlay.svelte';
import './app.css';

// Stream-Overlay (OBS): eigener Nur-Lese-Schlüssel, wird nicht gespeichert.
const overlay = new URLSearchParams(location.search).get('overlay');
const target = document.getElementById('app')!;
if (overlay) {
  document.documentElement.classList.add('overlay');
  mount(Overlay, { target, props: { token: overlay } });
} else {
  mount(App, { target });
}
