# PDF manual

1. Start the server with test data (`--log-only`), then `node capture.mjs <url> <output>` captures the
   images and `boxes.json` (positions of the highlighted elements) for English and German.
2. `node build.mjs <output> <pdf-folder>` builds `Screen-Citizen-Manual.pdf` and
   `Screen-Citizen-Anleitung.pdf`.

Texts and callouts are in `text.mjs`. A callout is `[target, text, direction, distance]` or
`[target, text, [x, y]]` with a fixed position in the image. Requires `playwright-core` and Chromium.
