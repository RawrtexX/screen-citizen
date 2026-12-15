import '@fontsource-variable/inter';
import { mount } from 'svelte';
import Gallery from './Gallery.svelte';
import '../app.css';

mount(Gallery, { target: document.getElementById('app')! });
