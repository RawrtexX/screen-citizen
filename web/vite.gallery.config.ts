// Öffentliche Layout-Galerie (statische Seite für GitHub Pages), getrennt vom Panel gebaut.
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  base: './',
  build: {
    outDir: 'dist-gallery',
    emptyOutDir: true,
    rollupOptions: { input: 'gallery.html' },
  },
});
