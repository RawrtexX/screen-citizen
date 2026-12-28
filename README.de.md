# Screen Citizen

**Deutsch** · [English](README.md)

Ein freies, quelloffenes Touch-Panel für **Star Citizen**: Knöpfe für Fahrwerk, Quantum, Energie,
Mining und alles andere auf Tablet oder Handy. Jedes Schiff kann ein eigenes
Layout mit eigenen Farben und eigener Anordnung bekommen.

> Status: **Vorabversion**. Noch offen ist der Praxistest im Spiel: nimmt Star Citizen die
> Tastendrücke an?

**Anleitung:** [Deutsch (PDF)](docs/Screen-Citizen-Anleitung.pdf) · [English (PDF)](docs/Screen-Citizen-Manual.pdf)

Was drin ist:

- Fertige Layouts für Flug, Kampf, Navigation, Mining und Bergung, auf Deutsch und Englisch.
- **Tastenbelegung mit einem Klick importieren**: liest die `actionmaps.xml` des Spiels und passt
  alle Knöpfe an die eigene Belegung an.
- **Energieverteilung** mit Maximalwerten für über 300 Schiffe.
- **Offizielle Spielverbindung** (freiwillig): echte Schalterstellungen, direkte Aktionen und Live-Anzeigen
  aus der Telemetrie von Star Citizen.
- **Schiffserkennung** über die `Game.log`: das passende Layout öffnet sich von selbst.
- **Baukasten am PC**: Oberfläche für Handy und Tablet aus Spielfunktionen auf einem 16:9-Raster zusammenstellen, mit eigenen Symbolen, Farblinien und Presets zum Sichern und Wiederherstellen.
- Zusatzfunktionen in der Desktop-App: Handelsrouten, Mining, Schiffsdaten, Spielgeschehen, Timer, Notizen, Checkliste.
- Handy und Tablet zeigen nur die fertige Oberfläche (plus Vollbild-Knopf), per QR-Code, verschlüsselt mit TLS 1.3.

Inoffizielles, unabhängiges Fan-Projekt. Es wird von Roberts Space Industries und Cloud Imperium
Games weder empfohlen noch unterstützt.

## Wie es funktioniert

```
Tablet / Handy ── Browser ── WebSocket ──► Screen Citizen (PC) ──► Tastendruck ──► Star Citizen
```

- Die PC-App startet einen kleinen Webserver. Gestaltet wird in der Desktop-App; Handy und Tablet zeigen die fertige Oberfläche als Web-Seite in jedem Browser.
- Ein Knopf schickt nur seine ID. Die PC-App schaut im Layout nach, welche Taste dazugehört, und
  drückt sie über Windows `SendInput` (Scancodes), genau wie eine echte Tastatur.
- Freiwillig: **Mit dem Spiel verbinden** nutzt die offizielle Telemetrie von Star Citizen auf deinem
  PC (im Spiel ab Werk aus). Knöpfe für Fahrwerk, Licht, Strom, Schilde und Flughilfen zeigen dann den
  echten Zustand, das Layout kann beim Mining, Bergen oder Scannen von selbst wechseln, und Anzeigen zeigen
  Schilde, Hülle, Treibstoff, Tempo, Täuschkörper, Quantenreise, Warnungen, Vitalwerte, Ort und den verfolgten Auftrag. Erlaubst du zusätzlich
  „Game Telemetry Actions“, wirken Knöpfe direkt im Spiel; was das Spiel dort nicht anbietet, läuft weiter
  über die Taste.
  Der Baukasten bietet dann auch Spielaktionen an, die gar keine Taste haben. Aktionen laufen nur, weil du einen Knopf drückst.
- Der Spielspeicher wird **nicht** gelesen und nichts ins Spiel eingeschleust. Ohne die offizielle
  Telemetrie liest Screen Citizen nur die Textdatei `Game.log` (und `actionmaps.xml` beim
  Tastenimport). Wo der echte Zustand nicht bekannt ist, zeigen Toggle-Knöpfe, was man gedrückt hat.
- Geräte im WLAN verbinden sich **verschlüsselt (TLS 1.3)** und brauchen einen 128-Bit-Zugangsschlüssel,
  der im QR-Code steckt. Details: [SECURITY.de.md](SECURITY.de.md).

## Ausprobieren (Windows)

Fertige Dateien gibt es bei jedem Lauf unter **Actions → CI → Artefakt `screen-citizen-windows`**:

- `Screen Citizen_…_x64-setup.exe`: Installer der Desktop-App (Baukasten und Zusatzfunktionen)
- `screen-citizen-server.exe`: nur der Server mit QR-Code in der Konsole, für Tablet/Handy

### Test: Handy oder Tablet

1. Desktop-App installieren und starten. Windows fragt nach der Firewall: **Private Netzwerke** erlauben.
2. **Gerät verbinden** öffnen und den QR-Code mit dem Handy scannen (gleiches WLAN).
3. Der Browser warnt einmalig vor dem Zertifikat („nicht privat“), weil es vom eigenen PC stammt.
   Fingerabdruck vergleichen, dann „Erweitert → Weiter“. Damit die Warnung für immer verschwindet
   (und die Seite als App installierbar wird): in **Gerät verbinden** den Abschnitt zum Zertifikat
   aufklappen und den Schritten folgen.
4. Star Citizen starten, ins Schiff setzen, auf dem Handy „Fahrwerk“ oder „Licht“ tippen.

Am Handy wird nichts eingestellt: Das Layout wählt man am PC (oder die Schiffserkennung tut es),
das Handy folgt sofort. Unten rechts gibt es einen Vollbild-Knopf.

Falls die Tasten in Star Citizen nicht ankommen: Screen Citizen einmal **als Administrator**
starten. Windows lässt Programme ohne Adminrechte keine Tasten an Programme mit Adminrechten schicken.

## Layouts anpassen

In der Desktop-App auf **Oberfläche gestalten** klicken: Funktionen aus dem Baukasten auf das Raster
ziehen, Beschriftung, Symbol und Farblinie einstellen. Unter **Layout-Einstellungen** stehen Name,
Farben, Schiffe, Energieverteilung und „Als neues Schiff kopieren“, unter **Eigene Presets** kann man
einen Stand sichern und später wiederherstellen.

Layouts sind JSON-Dateien, eine pro Schiff. Beim ersten Start werden die Beispiele angelegt
(Standard, Mining, Bergung, jeweils Deutsch und Englisch). Format und Tastennamen: [docs/layouts.de.md](docs/layouts.de.md).
Die Beispiel-Tasten sind Standard-Belegungen. Mit **Tastenbelegung importieren** in der Desktop-App übernimmt man die eigene
Belegung aus dem Spiel mit einem Klick (`…\StarCitizen\LIVE\user\client\0\Profiles\default\actionmaps.xml`).

## Layout-Galerie

Fertige Layouts zum Kopieren gibt es in der Galerie (`gallery/`, gebaut mit `npm run build:gallery`).
Eigene Layouts lassen sich über ein Issue „Layout einreichen“ teilen, siehe [gallery/README.de.md](gallery/README.de.md).

## Entwickeln

Voraussetzungen: Rust (stable), Node.js 22.

```sh
cd web && npm install && npm run build && cd ..
cargo run -p sc-server -- --log-only     # Server, Tasten nur protokollieren (http://127.0.0.1:7877, https://…:7878)
cargo run -p sc-telemetry --features mock --example mock_game   # nachgebildetes Spiel, Passphrase „test“
cd web && npm run dev                    # Oberfläche mit Hot-Reload (leitet an den Server weiter)
cargo test && (cd web && npm test)       # Tests
```

Desktop-App (Windows): `cd app/src-tauri && npx @tauri-apps/cli@2 dev`

| Ordner | Inhalt |
|---|---|
| `crates/sc-core` | Layout-Format, Tastennamen, Eingabe-Backends |
| `crates/sc-telemetry` | Eigener Client für die offizielle Telemetrie des Spiels (ohne CIG-Code) und nachgebildetes Spiel für Tests |
| `crates/sc-server` | Webserver, WebSocket, Layout-Ordner, `screen-citizen-server` |
| `app/src-tauri` | Desktop-App (Tauri 2): Baukasten und Zusatzfunktionen |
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
wurde durch Windows geschützt“: **Weitere Informationen → Trotzdem ausführen**. Signierte Versionen sind über das kostenlose
Programm der **SignPath Foundation** für Open-Source-Projekte geplant. Anleitung:
[docs/signpath.md](docs/signpath.md), Richtlinie: [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).
