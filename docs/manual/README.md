# PDF-Anleitung

1. Server mit Testdaten starten (`--log-only`), dann `node capture.mjs <url> <ausgabe>` nimmt die Bilder
   und `boxes.json` (Lage der markierten Elemente) für Deutsch und Englisch auf.
2. `node build.mjs <ausgabe> <pdf-ordner>` baut `Screen-Citizen-Anleitung.pdf` und `Screen-Citizen-Manual.pdf`.

Texte und Beschriftungen stehen in `text.mjs`. Eine Beschriftung ist `[ziel, text, richtung, abstand]`
oder `[ziel, text, [x, y]]` mit fester Position im Bild. Benötigt `playwright-core` und Chromium.
