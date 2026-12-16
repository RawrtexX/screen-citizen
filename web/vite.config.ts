import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// Im Entwicklungsmodus leitet Vite API und WebSocket an den laufenden Rust-Server weiter.
const server = 'http://127.0.0.1:7878';

export default defineConfig({
  plugins: [svelte()],
  // Große JSON-Daten (Schiffe) als JSON.parse statt Objekt-Literal: startet schneller.
  json: { stringify: true },
  server: {
    host: true,
    proxy: {
      '/api': server,
      '/ws': { target: server, ws: true },
    },
  },
});
