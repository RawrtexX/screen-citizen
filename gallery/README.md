# Layout gallery

**English** · [Deutsch](README.de.md)

The public gallery shows the bundled templates (`layouts/`) and layouts from the community
(`gallery/layouts/`). Every layout can be copied there as a code (`SC1:…`) or downloaded as a file, and
added in Screen Citizen under **Add layout**.

## Submit your own layout

The easiest way is an issue with the "Submit a layout" template: tap **Share** in the editor, copy the
code and paste it into the form. Or open a pull request that adds a file `gallery/layouts/<name>.json`:

```json
{
  "author": "Your in-game or GitHub name",
  "layout": { "name": "Cutlass Black", "description": "…", "ships": ["DRAK_Cutlass_Black"], "pages": [ … ] }
}
```

`layout` is a layout as described in [docs/layouts.md](../docs/layouts.md), without `id`. The tests check
every file. Submitted layouts are licensed like the project, under GPL-3.0-or-later.

## Build

```
cd web && npm run build:gallery   # → web/dist-gallery
```

On GitHub, `.github/workflows/pages.yml` builds the gallery on every push to `main` and publishes it with
GitHub Pages (Settings → Pages → Source "GitHub Actions"). Pages is free for public repositories.
