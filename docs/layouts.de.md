# Layout-Format

**Deutsch** · [English](layouts.md)

Am einfachsten gestaltet man die Oberfläche in der **Desktop-App**: **Oberfläche gestalten** öffnet
den Baukasten (Funktionen aus dem Spiel auf ein 16:9-Raster ziehen, Beschriftung, Symbol und Farblinie
einstellen). **Layout-Einstellungen** enthalten Name, Farben, Schiffe, Energieverteilung, Kopieren,
Teilen und Löschen; unter **Eigene Presets** sichert man einen Stand und stellt ihn später wieder
her. Erst **Speichern** schreibt die Datei; ungültige Tasten werden dabei mit Fehlermeldung abgelehnt.
Auf Handy und Tablet wird nichts bearbeitet: Sie zeigen immer die Oberfläche des Layouts, das am PC
gewählt ist.

Alles, was der Baukasten kann, steht auch in der JSON-Datei und lässt sich dort von Hand ändern.
Die Oberfläche selbst steht im Feld `phone` (siehe unten). `pages` und `groups` liefern die
Vorlage für Knöpfe und das Power-Modul; Layouts ohne `phone` bekommen daraus beim ersten Öffnen im
Baukasten eine Oberfläche.

Jede `.json`-Datei im Layout-Ordner ist ein Layout, meist eines pro Schiff. Der Dateiname
(ohne `.json`) ist die ID. Änderungen wirken, sobald man in der Desktop-App das Layout neu wählt. Fehlerhafte Dateien werden dort rot mit Fehlermeldung angezeigt.

Wo liegt der Ordner? In der Desktop-App unter **Gerät verbinden** steht der Pfad. Unter Windows meist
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
auf den Spielspeicher, keine Änderung an Spieldateien).

**Spielordner finden:** Beim ersten Start sucht Screen Citizen auf allen Laufwerken nach
`StarCitizen\LIVE` (bzw. `PTU`, `EPTU`, `HOTFIX`, `TECH-PREVIEW`): zuerst an den üblichen Orten
(`Program Files\Roberts Space Industries`, `RSI`, `Games` …), dann bis zu drei Ordnerebenen tief.
Wird nichts gefunden, sucht es jede Minute erneut und der Willkommensdialog bittet um den Ordner.
In den **Einstellungen** (Zahnrad) lässt sich der Ordner jederzeit eintragen (z. B. `D:\RSI`,
`D:\Games\StarCitizen` oder direkt `…\LIVE`); der Pfad wird in `settings.json` gespeichert und
gilt auch für den Tasten-Import. Feste Datei: `--game-log …`, abschalten: `--no-game-log`.

**Was erkannt wird** (Stand Spielversion 4.x): Einsteigen/Aussteigen über die Funkkanal-Meldungen
(„You have joined channel '<Schiff> : <Besitzer>'“), Pilotensitz über Quantum-/Navigationszeilen,
Tod, zerstörte Schiffe, Schutzzone, überwachter Raum, Gerichtsbarkeit, Aufträge und Ziele,
Quantum-Ziel und Ankunft, Serverbeitritt. Das Panel zeigt das im Werkzeug „Spielgeschehen“ und
nutzt es für den automatischen Layout-Wechsel.

### Automatischer Layout-Wechsel

Steigt man in ein Schiff, wechselt das Panel zum Layout, dessen `ships` das Schiff enthält. Hat das
Schiff kein eigenes Layout, kehrt es zum Standard zurück. Ist **Mit dem Spiel verbinden** eingerichtet,
erscheint ein Layout mit `"mode": "mining"`, `"salvage"` oder `"scan"` auch bei dieser Tätigkeit, danach
kommt das vorige zurück (`"none"`: nie). Beim Aussteigen bleibt das Layout; das
Handy springt selbst zur Zu-Fuß-Seite (siehe `foot` unten). Abschaltbar in den Einstellungen.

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

## Oberfläche für Handy und Tablet (`phone`)

```jsonc
"phone": {
  "columns": 16,                // 8 bis 24; die Zeilen folgen aus dem Format 16:9
  "pages": [
    { "id": "flug", "title": "Flug", "buttons": [
      { "id": "ph-gear", "label": "Fahrwerk", "key": "N", "icon": "ic:landing-gear",
        "color": "#36c6f4",     // optional: Farblinie oben am Knopf
        "col": 1, "row": 1, "span": 3, "rows": 2 }
    ] }
  ]
}
```

Ein freies Raster ohne Gruppen: Jeder Knopf hat Platz (`col`/`row`) und Größe (`span`/`rows`) in
Feldern. `icon` ist ein eigenes Symbol (`ic:<name>`) oder ein Emoji. Die Energieverteilung des
Layouts erscheint am Handy automatisch nach der ersten Schiffsseite. Knopf-IDs müssen im ganzen Layout eindeutig
sein. Wischen wechselt die Seite; im Querformat sieht man das ganze Raster auf einmal.

**Anzeigen:** Ein Knopf mit `"show"` ist stattdessen eine Anzeige: `shields`, `hull`, `fuel`, `quantum`,
`warnings`, `contract`, `flight`, `countermeasures`, `vitals` oder `place`. Dafür muss **Mit dem Spiel verbinden** eingerichtet sein. Sie löst nie etwas aus,
ihr `key` wird ignoriert.

**Aktionen ohne Taste:** `"direct": true` kennzeichnet einen Knopf, dessen `action` im Spiel keine Taste hat.
Er geht nur, solange das Spiel verbunden ist; sein `key` ist ein Platzhalter und wird nie gedrückt.

**Zu Fuß und im Schiff:** Eine Seite mit `"foot": true` ist eine Zu-Fuß-Seite. Solche Seiten stehen
am Handy immer vorn, danach kommen die Schiffsseiten, dahinter die Energie (Seite 1 zu Fuß, Seite 2
im Schiff, Seite 3 Energie). Das Handy springt selbst zur Zu-Fuß-Seite, wenn man das Schiff
verlässt, und zur ersten Schiffsseite, wenn man einsteigt. Hat ein Layout keine eigene Zu-Fuß-Seite,
zeigt das Handy die Seiten des Layouts mit `"onFoot": true` (Vorlage „Zu Fuß“).

Zusatzfunktionen wie Handelsrouten, Mining, Schiffsdaten, Timer und Notizen gehören nicht mehr ins
Layout, sondern stehen in der Desktop-App. Alte Layout-Dateien mit `widget`-Gruppen oder
`phone`-Plätzen an einzelnen Knöpfen werden weiter gelesen; die Felder werden ignoriert und beim
Speichern weggelassen.

Die Preise für Handel und Mining lädt die Desktop-App direkt von der kostenlosen
[UEX-API](https://uexcorp.space) (`api.uexcorp.uk`, ohne Konto). Das ist die einzige Verbindung
ins Internet und nur aktiv, wenn man diese Werkzeuge öffnet.

## Makros (mehrere Tasten nacheinander)

Ein Knopf kann nach seiner Taste weitere Schritte auslösen:

```json
{ "id": "depart", "label": "Startklar + Freigabe", "key": "RAlt+R", "action": "v_flightready",
  "then": [{ "delayMs": 3000, "key": "LAlt+N", "action": "v_atc_request", "label": "Landeerlaubnis" }] }
```

`delayMs` ist die Pause vor dem Schritt (Standard 300), `holdMs` hält die Taste. Höchstens 20 Schritte
und 30 Sekunden insgesamt. Ist das Spiel verbunden, geht jeder Schritt direkt ans Spiel, wenn es die Aktion
anbietet; lehnt es einen Schritt ab, endet das Makro dort. Ein Makro-Knopf kann nicht `hold` sein. Im Editor: Knopf antippen →
„Danach weitere Tasten (Makro)“.

## Teilen und Vorlagen

„Layout hinzufügen …“ in der Layout-Auswahl zeigt die Vorlagen, ein leeres Layout und das
Einfügen eines Codes von Freunden (`SC1:…`) oder einer `.json`-Datei. Im Editor erzeugt
„Teilen“ diesen Code bzw. die Datei. Ein Code enthält nur das Layout, keine Schlüssel.

## Stream-Overlay (OBS)

In den Einstellungen steht eine Adresse für eine OBS-Browserquelle. Sie zeigt das Spielgeschehen
mit durchsichtigem Hintergrund und hat einen **eigenen Schlüssel, der nur zuschauen darf**: Er kann
keine Tasten auslösen und keine Layouts ändern. „Neue Adresse“ macht die alte ungültig.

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
