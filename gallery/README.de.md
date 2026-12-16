# Layout-Galerie

**Deutsch** · [English](README.md)

Die öffentliche Galerie zeigt die mitgelieferten Vorlagen (`layouts/`) und Layouts aus der Community
(`gallery/layouts/`). Jedes Layout lässt sich dort als Code (`SC1:…`) kopieren oder als Datei laden und in
Screen Citizen unter **＋ Layout hinzufügen …** einfügen.

## Eigenes Layout einreichen

Am einfachsten über ein Issue mit der Vorlage „Layout einreichen“: Im Editor auf **Teilen** tippen, Code kopieren
und ins Formular einfügen. Oder per Pull Request eine Datei `gallery/layouts/<name>.json` anlegen:

```json
{
  "author": "Dein Name im Spiel oder auf GitHub",
  "layout": { "name": "Cutlass Black", "description": "…", "ships": ["DRAK_Cutlass_Black"], "pages": [ … ] }
}
```

`layout` ist ein Layout wie in [docs/layouts.de.md](../docs/layouts.de.md), ohne `id`. Die Tests prüfen jede Datei.
Eingereichte Layouts stehen wie das Projekt unter GPL-3.0-or-later.

## Bauen

```
cd web && npm run build:gallery   # → web/dist-gallery
```

Auf GitHub baut `.github/workflows/pages.yml` die Galerie bei jedem Push auf `main` und veröffentlicht sie mit
GitHub Pages (Einstellungen → Pages → Quelle „GitHub Actions“). Pages ist für öffentliche Repositorys kostenlos.
