# Screen Citizen

**English** · [Deutsch](README.de.md)

Screen Citizen is a free, open-source companion tool for Star Citizen that turns a phone or tablet
into a customizable touch control panel for keybinds and ship power distribution.

![Screen Citizen: power distribution on a tablet and a custom button grid on a phone](docs/images/hero.png)

> **Status: early preview.** The app builds and its tests pass, but real in-game testing is still in
> progress: whether Star Citizen accepts the simulated key presses on every setup, and live ship
> detection, have not been fully verified yet. Feedback and bug reports are welcome.

**Manual:** [English (PDF)](docs/Screen-Citizen-Manual.pdf) · [Deutsch (PDF)](docs/Screen-Citizen-Anleitung.pdf)

Unofficial and independent fan project. It is neither endorsed nor supported by Roberts Space
Industries or Cloud Imperium Games. Star Citizen® is a
trademark of Cloud Imperium Rights LLC.

## Features

- **Ready-made layouts** for flight, combat, navigation, mining and salvage, in English and German.
- **One-click keybinding import**: reads the game's `actionmaps.xml` and updates every button to your
  own bindings.
- **Power distribution panel** with +/− buttons per component and maximum values for 300+ ships
  (standard loadouts, from the Star Citizen Wiki API, bundled with the app).
- **Official game connection** (optional): real button states, direct actions and live displays from Star
  Citizen's own telemetry service.
- **Ship detection** from the game's `Game.log`: when you board a ship, its layout opens by itself and
  the panel takes on the colours of that manufacturer's MFDs.
- **Layout designer on the PC**: build the phone and tablet screen on a 16:9 grid with drag and drop,
  with your own labels, icons, colour lines, pages and presets to save and restore.
- **Macros**: one button can run several steps in a row (for example "Flight ready + request landing").
- **Extra tools in the desktop app**: trade routes and mining prices (UEX), ship data, game events
  from the log, timers, notes and a checklist, plus a read-only stream overlay for OBS.
- **Phones and tablets only display** the finished panel (with a fullscreen button). They connect by
  QR code, over TLS 1.3, inside your home network.
- **Share layouts** with friends as a short code (`SC1:…`) or a `.json` file.

| | |
|---|---|
| ![Power at your fingertips](docs/images/feature-1.png) | ![One click, all keys](docs/images/feature-2.png) |
| ![Your ship, your layout](docs/images/feature-3.png) | ![Your phone, your grid](docs/images/feature-4.png) |

## How it works

```
Phone / tablet ── browser ── WebSocket ──► Screen Citizen (PC) ──► key press ──► Star Citizen
```

- The PC app runs a small local web server. You design the panel in the desktop app; phones and
  tablets show it as a web page in any browser, nothing to install.
- A button only sends its ID. The PC app looks up which key belongs to it in the layout and presses
  it through Windows `SendInput` (scan codes), just like a real keyboard.
- Optional: **Connect to the game** uses Star Citizen's official telemetry service on your PC (off by
  default in the game). Buttons for landing gear, lights, power, shields and flight assists then show the
  real state, the layout can switch by itself while mining, salvaging or scanning, and displays show
  shields, hull, fuel, speed, countermeasures, quantum travel, warnings, your vitals, location and tracked contract. If you also allow “Game Telemetry
  Actions”, buttons act directly in the game; whatever the game does not offer there still uses the key.
  The toolbox then also offers game actions that have no key at all. An action only ever runs because you pressed a button.
- Screen Citizen does **not** read the game's memory and does **not** inject anything into the game
  or change game files. Without the official service it only reads the text log `Game.log` (and
  `actionmaps.xml` when you import keybindings). Where the real state is
  unknown, toggle buttons show what you pressed on the panel.
- Devices on your Wi-Fi connect **encrypted (TLS 1.3)** and need a 128-bit access key, which is in
  the QR code. Details: [SECURITY.md](SECURITY.md).

## Try it (Windows)

Builds are attached to every CI run under **Actions → CI → artifact `screen-citizen-windows`**:

- `Screen Citizen_…_x64-setup.exe`: installer for the desktop app (designer and extra tools)
- `screen-citizen-server.exe`: server only, shows the QR code in the console

### Connect a phone or tablet

1. Install and start the desktop app. When Windows asks about the firewall, allow **private networks**.
2. Open **Connect device** and scan the QR code with your phone (same Wi-Fi).
3. The browser warns once about the certificate ("not private"), because it was issued by your own
   PC. Compare the fingerprint, then choose "Advanced → Proceed". To get rid of the warning for good
   (and to install the panel as an app), open the certificate section in **Connect device** and
   follow the steps.
4. Start Star Citizen, sit in a ship and tap "Landing gear" or "Lights" on your phone.

Nothing is configured on the phone: you choose the layout on the PC (or ship detection does it), and
the phone follows right away.

If the keys don't arrive in Star Citizen, start Screen Citizen once **as administrator**. Windows does
not let programs without admin rights send keys to programs running with admin rights.

### Windows SmartScreen warning

The installer is not code-signed yet, so Windows SmartScreen may show "Windows protected your PC":
choose **More info → Run anyway**. Signed releases are planned through the free
[SignPath Foundation](https://signpath.org) program for open-source projects, see
[CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).

## Customizing layouts

In the desktop app click **Design the interface**: drag game functions from the toolbox onto the grid and
set label, icon and colour line. **Layout settings** hold name, colours, ships, power distribution
and "Copy as new ship"; **My presets** saves a state you can restore later.

Layouts are JSON files, one per ship. The examples (standard, mining, salvage, in English and German)
are created on first start. The default keys are Star Citizen's default bindings; **Import key
bindings** in the desktop app takes over your own bindings from the game in one click
(`…\StarCitizen\LIVE\user\client\0\Profiles\default\actionmaps.xml`).
File format and key names: [docs/layouts.md](docs/layouts.md).

## Layout gallery

Ready-made layouts to copy are in the gallery (`gallery/`, built with `npm run build:gallery`). You can
share your own layout through a "Submit a layout" issue, see [gallery/README.md](gallery/README.md).

## Development

Requirements: Rust (stable), Node.js 22.

```sh
cd web && npm install && npm run build && cd ..
cargo run -p sc-server -- --log-only     # server, only logs key presses (http://127.0.0.1:7877, https://…:7878)
cargo run -p sc-telemetry --features mock --example mock_game   # simulated game, passphrase "test"
cd web && npm run dev                    # UI with hot reload (proxies to the server)
cargo test && (cd web && npm test)       # tests
```

Desktop app (Windows): `cd app/src-tauri && npx @tauri-apps/cli@2 dev`

| Folder | Contents |
|---|---|
| `crates/sc-core` | Layout format, key names, input backends |
| `crates/sc-telemetry` | Own client for the game's official telemetry service (no CIG code) and a simulated game for tests |
| `crates/sc-server` | Web server, WebSocket, layout folder, `screen-citizen-server` |
| `app/src-tauri` | Desktop app (Tauri 2): designer and extra tools |
| `web` | Panel UI (Svelte + TypeScript) |
| `layouts` | Bundled example layouts (generated by `scripts/make-layouts.py`) |
| `branding` | Logo, app icon, promo images (`branding/src/render.mjs`) |
| `docs/manual` | PDF manual: screenshots (`capture.mjs`), texts (`text.mjs`), build (`build.mjs`) |

Contributions are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Data sources and credits

- Ship power values and loadouts (`web/src/data/ships.json`, `web/src/data/loadouts.json`):
  [Star Citizen Wiki](https://star-citizen.wiki) via [api.star-citizen.wiki](https://api.star-citizen.wiki),
  used non-commercially with attribution.
- Trade and mining prices: [UEX](https://uexcorp.space), free public API, loaded only when you open
  those tools.
- Star Citizen default key bindings (`crates/sc-core/data/sc-default-bindings.json`): generated from
  [quartermaster](https://github.com/NickHolmes-de/quartermaster) (MIT license), see [NOTICE](NOTICE).

## Privacy

No account, no ads, no usage tracking, no personal data collected. Everything runs on your PC and in your home
network. See [PRIVACY.md](PRIVACY.md).

## License

GPL-3.0-or-later, see [LICENSE](LICENSE).
