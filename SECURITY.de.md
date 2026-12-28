# Sicherheit

**Deutsch** · [English](SECURITY.md)

Screen Citizen löst auf dem Spiele-PC Tastendrücke aus und, wenn du es mit dem Spiel verbindest, direkt Spielaktionen. Wer Zugriff auf das Panel hat, kann also
auf diesem PC Tasten drücken. Diese Seite beschreibt, wie das abgesichert ist und wo die Grenzen liegen.

## Zugänge

| Zugang | Adresse | Verschlüsselung | Wer kommt hin |
|---|---|---|---|
| Geräte im WLAN | `https://<PC-IP>:7878` | TLS 1.3 | Geräte im selben Netz **mit** Zugangsschlüssel |
| Panel-Fenster am PC | `http://127.0.0.1:7877` | keine nötig, verlässt den PC nicht | nur Programme auf diesem PC **mit** Zugangsschlüssel |

Mit `--localhost-only` gibt es nur den zweiten Zugang.

Für das **Stream-Overlay** (OBS-Browserquelle) gibt es einen zweiten, eigenen Schlüssel
(`overlay-token.txt`). Er öffnet nur die WebSocket-Verbindung im Nur-Lesen-Modus: Tastendrücke,
Layouts und alle anderen Schnittstellen bleiben gesperrt. Erneuern in den Einstellungen.

## Maßnahmen

- **TLS 1.3 only** (rustls mit aws-lc-rs). TLS 1.2 und älter werden abgelehnt.
  Schlüsselaustausch bevorzugt **X25519MLKEM768** (hybrid, post-quanten-sicher), sonst X25519.
  Unverschlüsseltes HTTP auf dem WLAN-Port wird nicht beantwortet.
- **Eigene Mini-Zertifizierungsstelle pro Installation** (ECDSA P-256). Sie stellt das
  Server-Zertifikat aus (365 Tage, wird bei neuer IP oder 30 Tage vor Ablauf erneuert).
  Ohne Installation warnt der Browser beim ersten Verbinden. Wer das Zertifikat der Stelle
  (`/ca.crt`, öffentlich, ohne Schlüssel) einmal auf dem Handy installiert, bekommt keine
  Warnung mehr und kann das Panel als App installieren. Die Stelle ist per **Name Constraints**
  auf private Adressen (10/8, 172.16/12, 192.168/16, 100.64/10, 127/8, 169.254/16, fc00::/7,
  fe80::/10, ::1) und `localhost`/`*.local` beschränkt: Für öffentliche Webseiten ausgestellte
  Zertifikate wären ungültig (getestet). Beide privaten Schlüssel verlassen den PC nie.
  Panel und Konsole zeigen den **SHA-256-Fingerabdruck** zum Vergleichen.
- **Zugangsschlüssel** mit 128 Bit Zufall (Betriebssystem-Zufallsquelle), steckt im QR-Code.
  Ohne ihn antwortet jede Schnittstelle mit 401. Vergleich in konstanter Zeit.
- **Bremse gegen Durchprobieren**: nach 10 falschen Schlüsseln pro Minute wird die IP eine Minute gesperrt.
- **Schlüssel erneuern** im Panel (⧉ → „Neuen Zugangsschlüssel erzeugen“) oder mit `--new-token`.
  Alle anderen Geräte verlieren sofort den Zugang, auch bestehende WebSocket-Verbindungen.
- **Nur Knöpfe aus dem Layout**: Das Panel schickt Knopf-IDs, keine Tasten. Ein Gerät kann nur
  auslösen, was in einer Layout-Datei auf dem PC steht.
- **Schutz vor fremden Webseiten**: Anfragen mit fremdem `Origin` werden abgewiesen (403), die
  Seite darf nicht eingebettet werden, strenge Content-Security-Policy, `Referrer-Policy: no-referrer`
  (der Schlüssel in der Adresse wird nie weitergegeben), Antworten der Schnittstelle werden nicht zwischengespeichert.
- **Nur eigenes Netz**: Verbindungen von öffentlichen IP-Adressen werden abgewiesen (403), auch wenn
  der Port versehentlich im Router freigegeben ist. Erlaubt: privat (192.168.x, 10.x, 172.16–31.x),
  Loopback, Link-Local, 100.64/10 (z. B. Tailscale) und IPv6 ULA/Link-Local.
- **Bremse gegen Überflutung**: höchstens 40 Nachrichten am Stück und 20 pro Sekunde je Verbindung.
- **Schlüssel im Header**: Das Panel sendet den Schlüssel bei API-Aufrufen im Header
  `x-screen-citizen-token`, nicht in der Adresse.
- **Tasten-Import sicher**: Die `actionmaps.xml` wird nur gelesen, ohne DTD/Entitäten (kein XXE),
  höchstens 4 MiB. Die `Game.log` wird nur gelesen.
- **Grenzen für Layouts**: höchstens 200 Layouts zu je 256 KiB, Dateinamen nur `a–z 0–9 - _`.
- **Keine Verbindung ins Internet** durch den Server, keine Telemetrie, kein Konto. Es werden keine
  persönlichen Daten erhoben. Einzige Ausnahme: Die Werkzeuge „Handel“ und „Mining“ laden im Browser
  öffentliche Preise von `https://api.uexcorp.uk` (ohne Schlüssel, ohne Daten über dich). Die
  Content-Security-Policy erlaubt nur diese eine fremde Adresse.
- **Offizielle Telemetrie des Spiels** (freiwillig): Die Verbindung geht nur zu 127.0.0.1, weil das
  Spiel sie nicht verschlüsselt. „Local Services Access“ im Spiel auf „Local Only“ lassen. Die
  Passphrase lässt sich nur am PC setzen und löschen, wird nie zurückgegeben oder protokolliert und ist
  mit Windows-DPAPI für dein Windows-Konto verschlüsselt. Eine abgewiesene wird nicht erneut gesendet.
  Geräte lösen nur Spielaktionen aus, die in einer Layout-Datei stehen, nie über den Namen.
- **Makros begrenzt**: höchstens 20 Schritte, 30 Sekunden, nur Tasten und Spielaktionen aus der
  Layout-Datei; ein laufendes Makro startet nicht doppelt und endet, wenn das Spiel einen Schritt ablehnt.
- **Kein Eingriff ins Spiel**: kein Lesen des Spielspeichers, keine Injektion.

## Dateien

Im Datenordner (Windows: `%APPDATA%\Screen Citizen\config`):

| Datei | Inhalt |
|---|---|
| `token.txt` | Zugangsschlüssel |
| `tls/key.der` | privater TLS-Schlüssel |
| `tls/ca-key.der` | privater Schlüssel der eigenen Zertifizierungsstelle |
| `tls/ca.der`, `tls/ca-name.txt` | Zertifikat und Name der Zertifizierungsstelle |
| `tls/cert.der`, `tls/hosts.txt` | Zertifikat und Adressen, für die es gilt |
| `layouts/*.json` | Layouts |
| `overlay-token.txt` | Nur-Lesen-Schlüssel für das Stream-Overlay |
| `sdk-passphrase.bin` | Passphrase für die Telemetrie des Spiels (unter Windows verschlüsselt) |
| `settings.json` | gewählter Spielordner |

Der Ordner liegt im Benutzerprofil und ist nur für den eigenen Windows-Benutzer lesbar.

## Grenzen

- Wer im WLAN ist **und** den QR-Code sieht (z. B. Foto vom Bildschirm), hat Zugang. Dann Schlüssel erneuern.
- Wer den Spiele-PC selbst kontrolliert (Schadsoftware), kann ohnehin Tasten drücken; davor schützt Screen Citizen nicht.
- Öffentliche WLANs sind nicht vorgesehen.

## Fehler melden

Sicherheitsprobleme bitte nicht öffentlich als Issue, sondern privat an die Betreuer des Repositories melden.
