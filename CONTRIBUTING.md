# Contributing

Thanks for your interest in Screen Citizen! Bug reports, ideas, layouts and pull requests are welcome.
Issues and pull requests can be written in English or German.

## Reporting bugs

Open an issue and include:

- what you did, what you expected and what happened,
- your Windows version and Screen Citizen version (or CI run),
- the device and browser of the phone or tablet, if it is about the panel,
- for keybinding or ship detection problems: the relevant lines from `Game.log` or `actionmaps.xml`
  (remove anything personal, such as your handle, if you prefer).

Security problems: please do not open a public issue, see [SECURITY.md](SECURITY.md).

## Sharing layouts

Use the "Submit a layout" issue template, see [gallery/README.md](gallery/README.md).

## Pull requests

1. Fork the repository and create a branch from `main`.
2. Build and test as described in the [README](README.md#development):
   `cargo test` and `cd web && npm test` must pass.
3. Keep user-facing texts in both languages: English and German strings live in
   `web/src/lib/i18n.svelte.ts`.
4. Open a pull request against `main` and describe what changed and why.

Every pull request is reviewed before merge.

## Ground rules

- Screen Citizen only sends keyboard input, reads `Game.log`/`actionmaps.xml` and uses the game's
  official telemetry service. Do not copy files from CIG's SDK into this repository: its license is
  not compatible with the GPL. Changes that read or
  modify game memory, inject code into the game or automate gameplay will not be accepted.
- Do not add game assets, logos or third-party files without a license that allows redistribution.
- By contributing you agree that your contribution is licensed under GPL-3.0-or-later.
