# Security

**English** · [Deutsch](SECURITY.de.md)

Screen Citizen presses keys on the gaming PC and, if you connect it to the game, triggers game actions directly. Anyone with access to the panel can therefore press keys
on that PC. This page describes how access is protected and where the limits are.

## Reporting a vulnerability

Please do not open a public issue for security problems. Report them privately through GitHub's
**Security → Report a vulnerability** (private vulnerability reporting) or contact the repository
maintainer directly.

## Access paths

| Access | Address | Encryption | Who can connect |
|---|---|---|---|
| Devices on the Wi-Fi | `https://<PC-IP>:7878` | TLS 1.3 | Devices on the same network **with** the access key |
| Panel window on the PC | `http://127.0.0.1:7877` | not needed, never leaves the PC | Only programs on this PC **with** the access key |

With `--localhost-only` only the second path is available.

The **stream overlay** (OBS browser source) has a second, separate key (`overlay-token.txt`). It only
opens the WebSocket connection in read-only mode: key presses, layouts and all other endpoints stay
locked. It can be renewed in the settings.

## Measures

- **TLS 1.3 only** (rustls with aws-lc-rs). TLS 1.2 and older are rejected. Key exchange prefers
  **X25519MLKEM768** (hybrid, post-quantum), otherwise X25519. Plain HTTP on the Wi-Fi port gets no
  answer.
- **A private mini certificate authority per installation** (ECDSA P-256). It issues the server
  certificate (365 days, renewed on a new IP address or 30 days before expiry). Without installing it,
  the browser warns on the first connection. Installing the authority's certificate once on the phone
  (`/ca.crt`, public, without key) removes the warning and allows installing the panel as an app. The
  authority is limited by **name constraints** to private addresses (10/8, 172.16/12, 192.168/16,
  100.64/10, 127/8, 169.254/16, fc00::/7, fe80::/10, ::1) and `localhost`/`*.local`: certificates
  issued for public websites would be invalid (tested). Both private keys never leave the PC. Panel
  and console show the **SHA-256 fingerprint** for comparison.
- **Access key** with 128 bits of randomness (operating system random source), contained in the QR
  code. Without it every endpoint answers 401. Compared in constant time.
- **Brute-force brake**: after 10 wrong keys per minute the IP address is blocked for one minute.
- **Renew the key** in the panel or with `--new-token`. All other devices lose access immediately,
  including open WebSocket connections.
- **Only buttons from the layout**: the panel sends button IDs, not keys. A device can only trigger
  what is in a layout file on the PC.
- **Protection against other websites**: requests with a foreign `Origin` are rejected (403), the page
  cannot be embedded, strict Content Security Policy, `Referrer-Policy: no-referrer` (the key in the
  address is never passed on), API responses are not cached.
- **Home network only**: connections from public IP addresses are rejected (403), even if the port was
  forwarded in the router by mistake. Allowed: private (192.168.x, 10.x, 172.16–31.x), loopback,
  link-local, 100.64/10 (e.g. Tailscale) and IPv6 ULA/link-local.
- **Flood brake**: at most 40 messages in a burst and 20 per second per connection.
- **Key in a header**: the panel sends the key for API calls in the `x-screen-citizen-token` header,
  not in the URL.
- **Safe keybinding import**: `actionmaps.xml` is only read, without DTD/entities (no XXE), at most
  4 MiB. `Game.log` is only read.
- **Limits for layouts**: at most 200 layouts of 256 KiB each, file names only `a–z 0–9 - _`.
- **No internet connection** from the server, no telemetry, no account. No personal data is collected.
  Only exception: the "Trade" and "Mining" tools load public prices from `https://api.uexcorp.uk` in
  the browser (no key, no data about you). The Content Security Policy allows only this one external
  address.
- **Official game telemetry** (optional): the connection goes only to 127.0.0.1, because the game does
  not encrypt it. Keep “Local Services Access” in the game on “Local Only”. The passphrase can only be
  set or deleted on the PC, is never returned or logged, and is encrypted with Windows DPAPI for your
  Windows account. A rejected passphrase is not sent again. Devices can only trigger game
  actions that are in a layout file, never by name.
- **Limited macros**: at most 20 steps and 30 seconds, only keys and game actions from the layout file; a running
  macro does not start twice and stops when the game refuses a step.
- **No interference with the game**: no reading of game memory, no injection.

## Files

In the data folder (Windows: `%APPDATA%\Screen Citizen\config`):

| File | Contents |
|---|---|
| `token.txt` | Access key |
| `tls/key.der` | Private TLS key |
| `tls/ca-key.der` | Private key of the local certificate authority |
| `tls/ca.der`, `tls/ca-name.txt` | Certificate and name of the certificate authority |
| `tls/cert.der`, `tls/hosts.txt` | Certificate and the addresses it is valid for |
| `layouts/*.json` | Layouts |
| `overlay-token.txt` | Read-only key for the stream overlay |
| `sdk-passphrase.bin` | Passphrase for the game's telemetry (encrypted on Windows) |
| `settings.json` | Selected game folder |

The folder is in the user profile and only readable by your own Windows user.

## Limits

- Anyone who is on the Wi-Fi **and** sees the QR code (for example a photo of the screen) has access.
  In that case, renew the key.
- Anyone who controls the gaming PC itself (malware) can press keys anyway; Screen Citizen does not
  protect against that.
- Public Wi-Fi networks are not supported.
