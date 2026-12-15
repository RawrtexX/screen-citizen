# Screen Citizen

Ein freies, quelloffenes Touch-Panel für **Star Citizen**: Knöpfe für Fahrwerk, Quantum, Energie,
Mining und alles andere auf einem Touch-Monitor, Tablet oder Handy. Jedes Schiff kann ein eigenes
Layout mit eigenen Farben und eigener Anordnung bekommen.

> Status: **Vorabversion**. Noch offen ist der Praxistest im Spiel: nimmt Star Citizen die
> Tastendrücke an, und lässt der Touch-Monitor dem Spiel den Fokus?

**Anleitung:** [Deutsch (PDF)](docs/Screen-Citizen-Anleitung.pdf) · [English (PDF)](docs/Screen-Citizen-Manual.pdf)

Was drin ist:

- Fertige Layouts für Flug, Kampf, Navigation, Mining und Bergung, auf Deutsch und Englisch.
- **Tastenbelegung mit einem Klick importieren**: liest die `actionmaps.xml` des Spiels und passt
  alle Knöpfe an die eigene Belegung an.
- **Energieverteilung** mit Maximalwerten für über 300 Schiffe.
- **Schiffserkennung** über die `Game.log`: das passende Layout öffnet sich von selbst.
- Werkzeuge: Timer (z. B. Raffinerie), Checklisten, Notizen.
- Editor im Panel: Knöpfe auf einem Raster verschieben und skalieren, Farben, Seiten, Gruppen.
- Tablet und Handy per QR-Code, verschlüsselt mit TLS 1.3.

Inoffizielles Fan-Projekt, nicht mit Cloud Imperium Games verbunden.

## Wie es funktioniert

```
Touch-Monitor / Tablet / Handy ── Browser ── WebSocket ──► Screen Citizen (PC) ──► Tastendruck ──► Star Citizen
```

- Die PC-App startet einen kleinen Webserver. Das Panel ist eine Web-Seite und läuft in jedem Browser.
- Ein Knopf schickt nur seine ID. Die PC-App schaut im Layout nach, welche Taste dazugehört, und
  drückt sie über Windows `SendInput` (Scancodes), genau wie eine echte Tastatur.
- Es wird **nichts** aus dem Spiel gelesen und nichts ins Spiel eingeschleust. Deshalb kennt das
  Panel den echten Zustand im Spiel nicht; Toggle-Knöpfe zeigen nur, was man gedrückt hat.
- Geräte im WLAN verbinden sich **verschlüsselt (TLS 1.3)** und brauchen einen 128-Bit-Zugangsschlüssel,
  der im QR-Code steckt. Details: [SECURITY.md](SECURITY.md).

## Ausprobieren (Windows)

Fertige Dateien gibt es bei jedem Lauf unter **Actions → CI → Artefakt `screen-citizen-windows`**:

- `Screen Citizen_…_x64-setup.exe`: Installer der Desktop-App mit Panel-Fenster
- `screen-citizen-server.exe`: nur der Server mit QR-Code in der Konsole, für Tablet/Handy

### Test 1: Tablet oder Handy

1. `screen-citizen-server.exe` starten. Windows fragt nach der Firewall: **Private Netzwerke** erlauben.
2. QR-Code aus der Konsole mit dem Handy scannen (gleiches WLAN).
3. Der Browser warnt einmalig vor dem Zertifikat („nicht privat“), weil es vom eigenen PC stammt.
   Fingerabdruck mit der Konsole vergleichen, dann „Erweitert → Weiter“. Damit die Warnung für
   immer verschwindet (und das Panel als App installierbar wird): im Panel **Einstellungen →
   Sicherheitswarnung dauerhaft entfernen** folgen.
4. Star Citizen starten, ins Schiff setzen, auf dem Handy „Fahrwerk“ oder „Licht“ tippen.

### Test 2: Touch-Monitor am selben PC

1. Desktop-App installieren und starten. Das Panel-Fenster auf den Touch-Monitor schieben.
2. Star Citizen im Fenster- oder randlosen Modus auf dem Hauptmonitor starten.
3. Auf dem Touch-Monitor tippen. **Zu prüfen:** Bleibt Star Citizen das aktive Fenster, und kommen
   die Tasten an? (Das Panel-Fenster ist so eingestellt, dass es beim Antippen nicht aktiv werden soll.)

Falls die Tasten in Star Citizen nicht ankommen: Screen Citizen einmal **als Administrator**
starten. Windows lässt Programme ohne Adminrechte keine Tasten an Programme mit Adminrechten schicken.

## Layouts anpassen

Im Panel auf **✎** tippen: Knöpfe, Gruppen, Seiten, Farben und Tasten lassen sich direkt bearbeiten,
„Als neues Schiff kopieren“ legt ein eigenes Layout pro Schiff an.

Layouts sind JSON-Dateien, eine pro Schiff. Beim ersten Start werden die Beispiele angelegt
(Standard, Mining, Bergung, jeweils Deutsch und Englisch). Format und Tastennamen: [docs/layouts.md](docs/layouts.md).
Die Beispiel-Tasten sind Standard-Belegungen. Mit dem Tastatur-Symbol im Panel übernimmt man die eigene
Belegung aus dem Spiel mit einem Klick (`…\StarCitizen\LIVE\user\client\0\Profiles\default\actionmaps.xml`).

## Layout-Galerie

Fertige Layouts zum Kopieren gibt es in der Galerie (`gallery/`, gebaut mit `npm run build:gallery`).
Eigene Layouts lassen sich über ein Issue „Layout einreichen“ teilen, siehe [gallery/README.md](gallery/README.md).

## Entwickeln

Voraussetzungen: Rust (stable), Node.js 22.

```sh
cd web && npm install && npm run build && cd ..
cargo run -p sc-server -- --log-only     # Server, Tasten nur protokollieren (http://127.0.0.1:7877, https://…:7878)
cd web && npm run dev                    # Oberfläche mit Hot-Reload (leitet an den Server weiter)
cargo test && (cd web && npm test)       # Tests
```

Desktop-App (Windows): `cd app/src-tauri && npx @tauri-apps/cli@2 dev`

| Ordner | Inhalt |
|---|---|
| `crates/sc-core` | Layout-Format, Tastennamen, Eingabe-Backends |
| `crates/sc-server` | Webserver, WebSocket, Layout-Ordner, `screen-citizen-server` |
| `app/src-tauri` | Desktop-App (Tauri 2) mit Panel-Fenster |
| `web` | Panel-Oberfläche (Svelte + TypeScript) |
| `layouts` | Mitgelieferte Beispiel-Layouts (erzeugt von `scripts/make-layouts.py`) |
| `branding` | Logo, App-Icon, Werbegrafiken (`branding/src/render.mjs`) |
| `docs/manual` | PDF-Anleitung: Bilder (`capture.mjs`), Texte (`text.mjs`), Aufbau (`build.mjs`) |

## Schiffsdaten

Energiewerte der Schiffe: [Star Citizen Wiki](https://star-citizen.wiki) über
[api.star-citizen.wiki](https://api.star-citizen.wiki), nicht-kommerziell und mit
Quellenangabe genutzt (auch die Loadouts in `web/src/data/loadouts.json`). Die Schiffserkennung liest
nur die `Game.log` des Spiels mit. Handels- und Mining-Preise: [UEX](https://uexcorp.space), kostenlose
öffentliche API, im Browser geladen.

Standard-Tastenbelegung von Star Citizen (`crates/sc-core/data/sc-default-bindings.json`): erzeugt aus
[quartermaster](https://github.com/NickHolmes-de/quartermaster) (MIT-Lizenz), siehe [NOTICE](NOTICE).

## Lizenz

GPL-3.0-or-later, siehe [LICENSE](LICENSE).

## Windows-Warnung beim Installer

Der Installer ist (noch) nicht digital signiert. Windows SmartScreen zeigt deshalb „Der Computer
wurde durch Windows geschützt“: **Weitere Informationen → Trotzdem ausführen**. Kostenlose Wege zu
einer Signatur:

- **SignPath Foundation** (gewählt): kostenlose Code-Signatur für Open-Source-Projekte, braucht ein
  öffentliches Repo. Anleitung: [docs/signpath.md](docs/signpath.md), Richtlinie:
  [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).
- **Microsoft Store**: Registrierung für Einzelentwickler ist kostenlos; der Store signiert das
  MSIX-Paket selbst. Anleitung: [docs/microsoft-store.md](docs/microsoft-store.md).
