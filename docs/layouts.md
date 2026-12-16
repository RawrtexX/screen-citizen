# Layout-Format

Am einfachsten bearbeitet man Layouts direkt im Panel: **✎** antippen, dann Knöpfe antippen zum
Bearbeiten, „＋ Knopf“, „＋ Gruppe“ und „＋“ bei den Reitern zum Hinzufügen, Farben oben in der
Leiste. „Als neues Schiff kopieren“ legt ein eigenes Layout pro Schiff an. Erst **Speichern**
schreibt die Datei; ungültige Tasten werden dabei mit Fehlermeldung abgelehnt.

Alles, was der Editor kann, steht auch in der JSON-Datei und lässt sich dort von Hand ändern:

Jede `.json`-Datei im Layout-Ordner ist ein Layout, meist eines pro Schiff. Der Dateiname
(ohne `.json`) ist die ID. Änderungen wirken, sobald man im Panel das Layout neu wählt oder die
Seite neu lädt. Fehlerhafte Dateien werden im Panel rot mit Fehlermeldung angezeigt.

Wo liegt der Ordner? Im Panel auf ⧉ tippen, dort steht der Pfad. Unter Windows meist
`%APPDATA%\Screen Citizen\config\layouts`.

```jsonc
{
  "name": "Drake Cutlass Black",          // Anzeigename im Auswahlmenü
  "description": "Optional",
  "theme": {                              // optional, sonst Standardfarben
    "mfd": "auto",                        // MFD-Farben: "auto" = nach erkanntem Schiff,
                                          // oder fest: rsi, aegis, anvil, drake, origin, misc, crusader,
                                          // argo, cnou, esperia, aopoa, banu, gatac, mirai, kruger, greycat;
                                          // weglassen = die eigenen Farben darunter
    "background": "#030609",              // eigene Farben (auch Rückfall, wenn "auto" kein Schiff kennt)
    "surface": "#1f262e",                 // Knopf-Hintergrund
    "accent": "#4aa8ff",                  // Leuchtfarbe: aktive Knöpfe, Balken, Markierungen
    "text": "#e7eff8",
    "radius": 14,                         // Eckenradius in Pixeln
    "font": "system-ui, sans-serif"       // leer/Standard = Systemschrift (SF Pro, Segoe UI, sonst Inter)
  },
  "pages": [
    {
      "id": "flight",                     // eindeutig im Layout
      "title": "Flug",                    // Reiter oben
      "columns": 4,                       // Spalten im Raster (1–12)
      "groups": [
        {
          "title": "Start & Landung",     // optional
          "buttons": [
            {
              "id": "landing_gear",       // eindeutig im Layout
              "label": "Fahrwerk",
              "key": "N",                 // Taste oder Kombination, z. B. "LAlt+N"
              "mode": "tap",              // tap | hold | long
              "holdMs": 1000,             // nur bei "long": Haltedauer
              "toggle": true,             // Knopf leuchtet abwechselnd an/aus
              "color": "#ff6b5b",         // eigene Akzentfarbe
              "span": 2                   // Breite in Spalten
            }
          ]
        }
      ]
    }
  ]
}
```

Zusätzlich hat jeder Knopf `"rows"` (Höhe in Zeilen, Standard 1) und optional `"col"`/`"row"`
(feste Position im Raster, ab 1). Ohne Position wird er automatisch einsortiert. Im Editor setzt
man beides per Drag-and-drop: Knopf ziehen zum Verschieben (auf einen belegten Platz = tauschen),
Ecke unten rechts ziehen zum Vergrößern, leere Zelle antippen für einen neuen Knopf.

## Power-Modul (Energieverteilung)

Eine Gruppe kann statt oder zusätzlich zu Knöpfen ein Power-Modul enthalten. Es zeigt die
Segmente des Kraftwerks und je Komponente eine Säule mit **+** und **−**.

```jsonc
{
  "title": "Energieverteilung",
  "power": {
    "total": 12,                 // Segmente des Kraftwerks
    "reset": "F8",               // optional: Taste „Verteilung zurücksetzen“
    "components": [
      { "id": "pw_weapons", "label": "", "icon": "weapons", "max": 6, "start": 3, "up": "F5", "down": "LAlt+F5" }
    ]
  }
}
```

| Feld | Bedeutung |
|---|---|
| `icon` | `weapons`, `shields`, `thrusters`, `quantum`, `coolers`, `lifesupport`, `radar`, `tractor`, `other` |
| `label` | leer = Name passend zum Symbol in der eingestellten Sprache |
| `max` | nutzbare Segmente dieser Komponente **mit deinem Fitting** |
| `start` | Stand nach dem Einsteigen bzw. nach „Zurücksetzen“ |
| `up` / `down` | Tasten für mehr/weniger Energie; ohne Taste ist der Knopf ausgegraut |

Die IDs der Komponenten müssen im ganzen Layout eindeutig sein. Intern heißen die Knöpfe
`<id>.up`, `<id>.down` und `<modul-id>.reset`.

**Wichtig:** Das Spiel meldet die echte Verteilung nicht nach außen. Die Anzeige zählt mit,
was im Panel gedrückt wurde, und begrenzt auf `max` und `total`. Ändert man die Verteilung
anders (Maus im Spiel, Schaden), mit „Zurücksetzen“ wieder angleichen. Welche Tasten Star Citizen
für die Energieverteilung kennt, steht im Spiel unter Optionen → Tastenbelegung; nicht belegte
Aktionen dort eine Taste geben und dieselbe hier eintragen.

## Schiffe und automatische Werte

Ein Layout kann Schiffen zugeordnet werden (im Editor unter „Schiffe“ oder in der Datei):

```json
"ships": ["MISC_Prospector", "DRAK_Cutlass_Black"]
```

Setzt du dich im Spiel auf den Pilotensitz eines dieser Schiffe, wechselt das Panel
automatisch zu diesem Layout. Lackierungen und Sondermodelle mit gleichem Namen zählen mit.

Ein Power-Modul mit `"auto": true` übernimmt Gesamtsegmente und Maxima vom erkannten
Schiff (oder, wenn keins erkannt ist, vom ersten Schiff in `ships`). Komponenten werden
über ihre `id` oder ihr `icon` zugeordnet (`weapons`, `shields`, `thrusters`, `coolers`,
`radar`, `lifesupport`, `tractor`, `mining`, `salvage`). Für Quantum liefern die Daten
keinen Wert, der bleibt wie eingetragen. Im Editor kannst du die Werte eines Schiffs auch
fest übernehmen („Werte von Schiff übernehmen“).

Die Werte stammen aus der [Star Citizen Wiki API](https://api.star-citizen.wiki) und gelten
für das Standard-Fitting. Sie liegen dem Programm bei (`web/src/data/ships.json`), es braucht
also kein Internet. Aktualisieren: `node scripts/update-ships.mjs`.

### Erkennung über die Game.log

Der Server liest nur die Textdatei `Game.log`, die Star Citizen selbst schreibt (kein Zugriff
auf den Spielspeicher, keine Änderung an Spieldateien). Gesucht wird in den üblichen Ordnern
(`…\Roberts Space Industries\StarCitizen\LIVE`, `PTU`, `EPTU` auf den Laufwerken C bis F).
Liegt das Spiel woanders: `--game-log "X:\Pfad\StarCitizen\LIVE\Game.log"`.
Abschalten: `--no-game-log`.

## Sprache

Die Oberfläche gibt es auf Deutsch und Englisch. Beschriftungen in den Layouts sind eigene Texte
und werden nicht übersetzt. Ein Layout kann `"lang": "de"` oder `"lang": "en"` tragen: dann zeigt
das Panel es nur in dieser Sprache an. Layouts ohne `lang` erscheinen immer.

## Aktionen und Tastenimport

Ein Knopf kann statt nur einer Taste eine **Aktion aus dem Spiel** tragen, z. B.
`"action": "v_toggle_landing_system"`. Beim Import der Tastenbelegung (Tastatur-Symbol im Panel,
`POST /api/keybinds/import`) setzt Screen Citizen `key` und `mode` aller Knöpfe mit Aktion auf die
Belegung aus der `actionmaps.xml` des Spielers. Fehlt eine eigene Belegung, gilt die
Standardbelegung des Spiels. Aktionen, die nur auf Maus oder Joystick liegen, bleiben unverändert.

Im Power-Modul heißen die Felder `upAction`/`downAction` pro Komponente und `resetAction`.

## Werkzeuge (Widgets)

Eine Gruppe kann statt Knöpfen ein Werkzeug zeigen:

```json
{ "title": "Timer", "widget": { "type": "timer", "presets": [{ "label": "Raffinerie", "minutes": 180 }] } }
{ "title": "Checkliste", "widget": { "type": "checklist", "items": ["Treibstoff", "Munition"] } }
{ "title": "Notizen", "widget": { "type": "notes" } }
```

Laufende Timer, Häkchen und Notizen speichert jedes Gerät selbst (im Browser).

## Modi

| `mode` | Verhalten |
|---|---|
| `tap` | Kurzer Tastendruck (Standard) |
| `hold` | Taste bleibt gedrückt, solange der Finger auf dem Knopf liegt |
| `long` | Taste wird für `holdMs` Millisekunden gehalten (z. B. Aussteigen) |

## Tastennamen

Buchstaben `A`–`Z`, Ziffern `0`–`9`, `F1`–`F12`, `Esc`, `Tab`, `Enter`, `Space`, `Backspace`,
`LShift`/`RShift`, `LCtrl`/`RCtrl`, `LAlt`/`RAlt`, `Up`/`Down`/`Left`/`Right`, `Insert`, `Delete`,
`Home`, `End`, `PageUp`, `PageDown`, Ziffernblock `Num0`–`Num9`, `NumPlus`, `NumMinus`,
`NumMultiply`, `NumDivide`, `NumPeriod`, `NumEnter`, sowie `Minus`, `Equals`, `LBracket`,
`RBracket`, `Semicolon`, `Apostrophe`, `Grave`, `Backslash`, `Comma`, `Period`, `Slash`.
Die Schreibweisen aus Star Citizens Keybind-Dateien (`lalt`, `np_1`, …) gehen auch.

Die Buchstaben meinen die **Position auf einer US-Tastatur** (Scancode), so wie Star Citizen sie
intern benennt. Auf einer deutschen Tastatur liegen `Y` und `Z` also vertauscht. Ob Star Citizen
das bei dir genauso sieht, gehört zu den ersten Tests: Am besten einen Knopf mit `Y` und einen mit
`Z` ausprobieren.

## Wichtig: Zustand im Spiel

Star Citizen hat keine Schnittstelle, über die das Panel den echten Zustand (Fahrwerk draußen,
Schilde an …) lesen kann. Toggle-Knöpfe zeigen nur, wie oft man sie gedrückt hat. Mit ⟲ setzt
man die Anzeige zurück, wenn sie nicht mehr zum Spiel passt.
