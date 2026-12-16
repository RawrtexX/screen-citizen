// Texte der Anleitung. Jede Sprache baut ihr HTML selbst, damit Satzbau und Bilder passen.
const disclaimerDe = 'Inoffizielles Fan-Projekt. Nicht mit Cloud Imperium Games verbunden. Star Citizen® ist eine Marke von Cloud Imperium Rights LLC.';
const disclaimerEn = 'Unofficial fan project. Not affiliated with Cloud Imperium Games. Star Citizen® is a trademark of Cloud Imperium Rights LLC.';

export const TEXT = {
  de: {
    title: 'Anleitung',
    build: ({ fig, logo, version }) => `
<div class="cover">${logo}<h1>Screen <b>Citizen</b></h1><div class="sub">Anleitung · Dein kostenloses Touch-Panel für Star Citizen</div>
<div class="meta">Version ${version} · Deutsch</div><div class="disc">${disclaimerDe}</div></div>

<section>
<h1>Inhalt</h1>
<ol class="toc">
<li>Was ist Screen Citizen?</li><li>Installation</li><li>Erste Schritte</li><li>Tablet oder Handy verbinden</li>
<li>Tastenbelegung importieren</li><li>Die Oberfläche</li><li>Energieverteilung</li><li>Schiffserkennung</li>
<li>Anpassen mit dem Editor</li><li>Werkzeuge: Timer, Checkliste, Notizen</li><li>Sicherheit und Datenschutz</li><li>Hilfe bei Problemen</li>
</ol>
<h2><span class="n">1</span>Was ist Screen Citizen?</h2>
<p class="lead">Screen Citizen macht aus einem Tablet, einem Handy oder einem zweiten Touch-Monitor ein Bedienfeld für Star Citizen. Du tippst auf einen Knopf, und auf dem Spiele-PC wird die passende Taste gedrückt.</p>
<ul>
<li>Knöpfe für Fahrwerk, Flight Ready, Licht, Schilde, Abwehr und vieles mehr</li>
<li>Energieverteilung mit den Werten deines Schiffs</li>
<li>Übernimmt deine Tastenbelegung aus dem Spiel mit einem Klick</li>
<li>Erkennt, in welchem Schiff du sitzt, und zeigt das passende Layout</li>
<li>Timer, Startcheckliste und Notizen</li>
<li>Kostenlos, Open Source (GPL-3.0), verschlüsselt, ohne Konto und ohne Internet</li>
</ul>
<div class="tip"><b>Fair Play:</b> Screen Citizen drückt nur Tasten, wie deine Tastatur. Es liest keinen Spielspeicher und verändert keine Spieldateien. Gelesen werden nur zwei Textdateien, die das Spiel selbst schreibt: <code>Game.log</code> (für die Schiffserkennung) und <code>actionmaps.xml</code> (deine Tastenbelegung).</div>
<h3>Was du brauchst</h3>
<ul><li>Windows 10 oder 11 mit Star Citizen</li><li>Ein Tablet oder Handy im selben WLAN, oder einen Touch-Monitor am PC</li></ul>
</section>

<section>
<h2><span class="n">2</span>Installation</h2>
<ol class="steps">
<li>Lade den Installer <code>Screen-Citizen_…_x64-setup.exe</code> von der GitHub-Seite des Projekts herunter (Bereich „Releases“).</li>
<li>Starte den Installer. Windows zeigt eventuell „Der Computer wurde durch Windows geschützt“, weil die Datei nicht kostenpflichtig signiert ist. Klicke auf <b>Weitere Informationen</b> und dann auf <b>Trotzdem ausführen</b>.</li>
<li>Starte <b>Screen Citizen</b>. Die Windows-Firewall fragt, ob die App im Netzwerk erreichbar sein darf. Erlaube nur <b>Private Netzwerke</b>.</li>
<li>Es öffnet sich ein Fenster mit dem Panel. Ziehe es auf deinen Touch-Monitor oder lass es auf dem Hauptbildschirm, wenn du ein Tablet benutzt.</li>
</ol>
<div class="tip">Das Panel-Fenster nimmt dem Spiel den Fokus nicht weg: Tippst du darauf, bleibt Star Citizen aktiv und bekommt die Taste.</div>
<h2 style="margin-top:22px"><span class="n">3</span>Erste Schritte</h2>
<p>Beim ersten Start begrüßt dich ein kurzer Assistent. Er führt dich in vier Schritten durch die Einrichtung. Du öffnest ihn später jederzeit über das Fragezeichen.</p>
${fig('welcome', [['steps', 'Vier Schritte zum Start', 'l', 40], ['lang', 'Sprache wählen', 'b', 60], ['go', 'Assistent schließen', 'b', 50]])}
</section>

<section>
<h2><span class="n">4</span>Tablet oder Handy verbinden</h2>
<ol class="steps">
<li>Tippe oben rechts auf das Geräte-Symbol.</li>
<li>Scanne den QR-Code mit der Kamera deines Tablets oder Handys. Beide Geräte müssen im selben WLAN sein.</li>
<li>Der Browser warnt beim ersten Mal („Verbindung nicht privat“). Das ist hier normal, denn das Zertifikat hat dein PC selbst erstellt. Wähle <b>Erweitert → Weiter</b>.</li>
<li>Tipp: Im Browser-Menü <b>„Zum Startbildschirm hinzufügen“</b> wählen. Dann startet das Panel wie eine App im Vollbild.</li>
</ol>
${fig('connect', [['qr', 'Mit der Kamera scannen', 'r', 80], ['fp', 'Fingerabdruck zur Kontrolle', 'r', 30], ['rotate', 'Alle Geräte abmelden', 'r', 60]])}
<div class="warn">Wer den QR-Code sieht, kann das Panel benutzen. Zeige ihn nicht im Stream. Ist er doch zu sehen gewesen: <b>Neuen Zugangsschlüssel erzeugen</b>, dann ist der alte Code wertlos.</div>
</section>

<section>
<h2><span class="n">5</span>Tastenbelegung importieren</h2>
<p>Die Knöpfe kennen die Aktion im Spiel (zum Beispiel „Fahrwerk“). Ein Klick reicht, und jeder Knopf bekommt die Taste, die du in Star Citizen eingestellt hast.</p>
<ol class="steps">
<li>Tippe oben auf das Tastatur-Symbol.</li>
<li>Tippe auf <b>Jetzt importieren</b>. Screen Citizen findet deine <code>actionmaps.xml</code> im Spielordner selbst.</li>
<li>Fertig. Die Liste zeigt, wie viele Tasten in welchem Layout angepasst wurden.</li>
</ol>
${fig('keys', [['btn', 'Ein Klick genügt', 'r', 40], ['result', 'Was angepasst wurde', 'r', 40], ['other', 'Spiel woanders installiert?', 'b', 50]])}
<div class="tip">Hast du im Spiel Tasten geändert? Danach einfach noch einmal importieren. Liegt das Spiel nicht im üblichen Ordner, wähle unter <b>„Andere Datei verwenden“</b> die Datei <code>StarCitizen\\LIVE\\user\\client\\0\\Profiles\\default\\actionmaps.xml</code> aus.</div>
</section>

<section>
<h2><span class="n">6</span>Die Oberfläche</h2>
${fig('overview', [
  ['layout', 'Layout wählen', [170, 150]], ['tabs', 'Seiten', [370, 150]], ['ship', 'Erkanntes Schiff', [600, 150]],
  ['connect', 'Gerät verbinden', [900, 150]], ['help', 'Hilfe', [1125, 150]],
  ['button', 'Antippen = Taste drücken', 'b', 60], ['key', 'Taste im Spiel', [1010, 300]],
])}
<table>
<tr><th>Knopf-Art</th><th>So funktioniert er</th></tr>
<tr><td>Kurz drücken</td><td>Tippen sendet einen kurzen Tastendruck.</td></tr>
<tr><td>Halten</td><td>Die Taste bleibt gedrückt, solange dein Finger auf dem Knopf liegt (z. B. Freie Sicht).</td></tr>
<tr><td>Lang drücken</td><td>Ein Tipp hält die Taste für eine feste Zeit (z. B. Autoland, NAV/SCM). Angezeigt als „lang“.</td></tr>
<tr><td>An/Aus</td><td>Der Knopf leuchtet nach dem Tippen. Das Spiel meldet den echten Zustand nicht; mit ⟲ setzt du die Anzeige zurück.</td></tr>
</table>
<p>Der Punkt ganz rechts zeigt die Verbindung: grün = verbunden, gelb = verbindet, rot = getrennt.</p>
</section>

<section>
<h2><span class="n">7</span>Energieverteilung</h2>
<p>Auf der Seite <b>Systeme</b> verteilst du die Energie-Segmente deines Schiffs auf Waffen, Triebwerke, Schilde und Kühler.</p>
${fig('power', [
  ['source', 'Werte vom erkannten Schiff', 'r', 60], ['bar', 'Belegte Segmente', 'b', 40], ['resetbtn', 'Alles zurücksetzen', 'b', 60],
  ['plus', 'Mehr Energie', 'r', 70], ['minus', 'Weniger Energie', 'r', 70], ['column', 'Stand dieser Komponente', 'r', 140],
])}
<ul>
<li><b>+</b> und <b>−</b> senden die Tasten aus dem Spiel (Standard: <kbd>F5</kbd>–<kbd>F7</kbd>, mit <kbd>Alt</kbd> für weniger) und zählen in der Anzeige mit.</li>
<li>Gesamtzahl und Maximalwerte kommen automatisch für über 300 Schiffe. Grundlage ist das Standard-Fitting (Daten: Star Citizen Wiki).</li>
<li><b>Wichtig:</b> Das Spiel meldet den echten Stand nicht. Weicht die Anzeige ab, tippe auf <b>Zurücksetzen</b>: Im Spiel und im Panel gilt dann wieder die Grundverteilung.</li>
</ul>
</section>

<section>
<h2><span class="n">8</span>Schiffserkennung</h2>
<p>Setzt du dich auf den Pilotensitz, schreibt Star Citizen das in seine Protokolldatei <code>Game.log</code>. Screen Citizen liest mit und zeigt das Schiff oben in der Leiste.</p>
<ul>
<li>Ist einem Layout das Schiff zugeordnet, wechselt das Panel automatisch dorthin. Die Beispiel-Layouts „Mining“ und „Bergung“ sind schon für Prospector, MOLE, Vulture und Reclaimer eingerichtet.</li>
<li>Ein Power-Modul mit „Automatisch an erkanntes Schiff anpassen“ übernimmt sofort die Werte des Schiffs.</li>
<li>Die Farben des Panels wechseln zu den MFD-Farben des Herstellers: Drake leuchtet orange, Aegis cyan, Anvil grün, Origin champagner, MISC türkis, Argo gelb und so weiter.</li>
<li>Steigst du aus, verschwindet der Name wieder.</li>
</ul>
<div class="tip">Eigenes Layout für dein Schiff: Layout öffnen, ✎ Bearbeiten, <b>„Als neues Schiff kopieren“</b>, dann unter <b>Schiffe</b> dein Schiff suchen und hinzufügen.</div>
<h2 style="margin-top:22px"><span class="n">9</span>Anpassen mit dem Editor</h2>
<p>Tippe auf ✎. Jetzt kannst du alles ändern; mit <b>Speichern</b> übernimmst du es. Unter <b>MFD-Farben</b> wählst du „Automatisch (nach Schiff)“, einen festen Hersteller oder „Eigene Farben“.</p>
${fig('editor', [
  ['colors', 'Name und MFD-Farben', 'b', 30], ['ships', 'Schiffe zuordnen', 'b', 40], ['addrow', 'Gruppen, Power-Modul, Timer …', 'b', 30],
  ['save', 'Speichern', 'b', 40], ['handle', 'Ecke ziehen = Größe', 'r', 40], ['empty', 'Neuen Knopf anlegen', 'b', 40], ['cell', 'Ziehen = verschieben', 'b', 60],
])}
</section>

<section>
<h3>Einen Knopf bearbeiten</h3>
<p>Tippe im Editor auf einen Knopf. Am einfachsten suchst du die <b>Aktion im Spiel</b> (z. B. „landing“): Taste, Drück-Art und Beschriftung werden dann automatisch gesetzt, und der Import hält die Taste aktuell.</p>
${fig('button-editor', [['action', 'Gewählte Spielaktion', 'r', 60], ['search', 'Aktion suchen', 'r', 60], ['label', 'Beschriftung', 'r', 60], ['key', 'Taste (falls ohne Aktion)', 'r', 60], ['mode', 'Kurz, halten oder lang', 'r', 60]])}
<p>Tasten schreibst du so: <kbd>N</kbd>, <kbd>F5</kbd>, <kbd>LAlt+N</kbd>, <kbd>RCtrl+Num5</kbd>. Die komplette Liste steht in <code>docs/layouts.md</code>.</p>
</section>

<section>
<h2><span class="n">10</span>Werkzeuge: Timer, Checkliste, Notizen</h2>
${fig('tools', [['presets', 'Timer mit einem Tipp', 'r', 40], ['custom', 'Eigene Dauer: 15, 1:30, 2h', 'b', 40], ['running', 'Läuft – mit Ton und Vibration', 'b', 30], ['checklist', 'Abhaken vor dem Start', 'b', 40], ['notes', 'Notizen bleiben gespeichert', 't', 30]])}
<p>Timer laufen weiter, auch wenn du die Seite wechselst oder das Tablet sperrst. Checkliste und Notizen werden auf dem jeweiligen Gerät gespeichert. Im Editor fügst du mit <b>＋ Timer</b>, <b>＋ Notizen</b> und <b>＋ Checkliste</b> eigene hinzu.</p>
</section>

<section>
<h2><span class="n">11</span>Sicherheit und Datenschutz</h2>
<ul>
<li><b>Verschlüsselt:</b> Tablet und PC sprechen nur über TLS 1.3 miteinander, mit einem eigenen Zertifikat pro Installation und modernem Schlüsselaustausch.</li>
<li><b>Zugangsschlüssel:</b> 128 Bit, steckt im QR-Code. Nach 10 falschen Versuchen pro Minute wird gesperrt.</li>
<li><b>Nur dein Netzwerk:</b> Zugriffe aus dem Internet werden abgewiesen, auch wenn ein Port versehentlich freigegeben ist.</li>
<li><b>Nur Knöpfe aus dem Layout:</b> Ein Gerät kann keine beliebigen Tasten senden.</li>
<li><b>Kein Konto, keine Telemetrie, kein Internet.</b> Es werden keine persönlichen Daten erhoben.</li>
</ul>
<h2 style="margin-top:22px"><span class="n">12</span>Hilfe bei Problemen</h2>
<table>
<tr><th>Problem</th><th>Lösung</th></tr>
<tr><td>Tablet findet das Panel nicht</td><td>Selbes WLAN? Firewall-Abfrage für <b>Private Netzwerke</b> erlaubt? Gast-WLANs trennen Geräte oft voneinander.</td></tr>
<tr><td>„Zugangsschlüssel falsch“</td><td>Der Schlüssel wurde erneuert. QR-Code neu scannen.</td></tr>
<tr><td>Knopf drückt die falsche Taste</td><td>Tasten importieren (Tastatur-Symbol). Ohne Spielaktion: Taste im Editor prüfen.</td></tr>
<tr><td>Spiel reagiert nicht</td><td>Star Citizen muss das aktive Fenster sein. Läuft das Spiel als Administrator, Screen Citizen ebenfalls als Administrator starten.</td></tr>
<tr><td>Energie-Anzeige stimmt nicht</td><td><b>Zurücksetzen</b> tippen. Das Spiel meldet den echten Stand nicht.</td></tr>
<tr><td>Schiff wird nicht erkannt</td><td>Nur der Pilotensitz zählt. Liegt das Spiel woanders, kann der Pfad zur <code>Game.log</code> mit <code>--game-log</code> angegeben werden.</td></tr>
</table>
<p style="margin-top:20px;font-size:9pt;color:#6a8090">Screen Citizen ist frei (GPL-3.0). Schiffsdaten: Star Citizen Wiki (api.star-citizen.wiki). ${disclaimerDe}</p>
</section>`,
  },

  en: {
    title: 'Manual',
    build: ({ fig, logo, version }) => `
<div class="cover">${logo}<h1>Screen <b>Citizen</b></h1><div class="sub">Manual · Your free touch panel for Star Citizen</div>
<div class="meta">Version ${version} · English</div><div class="disc">${disclaimerEn}</div></div>

<section>
<h1>Contents</h1>
<ol class="toc">
<li>What is Screen Citizen?</li><li>Installation</li><li>First steps</li><li>Connect a tablet or phone</li>
<li>Import key bindings</li><li>The interface</li><li>Power distribution</li><li>Ship detection</li>
<li>Customise with the editor</li><li>Tools: timers, checklist, notes</li><li>Security and privacy</li><li>Troubleshooting</li>
</ol>
<h2><span class="n">1</span>What is Screen Citizen?</h2>
<p class="lead">Screen Citizen turns a tablet, a phone or a second touch monitor into a control panel for Star Citizen. You tap a button, and the matching key is pressed on your gaming PC.</p>
<ul>
<li>Buttons for landing gear, Flight Ready, lights, shields, countermeasures and much more</li>
<li>Power distribution with your ship's values</li>
<li>Imports your key bindings from the game in one click</li>
<li>Detects which ship you are sitting in and shows the matching layout</li>
<li>Timers, pre-flight checklist and notes</li>
<li>Free, open source (GPL-3.0), encrypted, no account and no internet needed</li>
</ul>
<div class="tip"><b>Fair play:</b> Screen Citizen only presses keys, like your keyboard. It does not read game memory and does not change game files. It only reads two text files the game writes itself: <code>Game.log</code> (for ship detection) and <code>actionmaps.xml</code> (your key bindings).</div>
<h3>What you need</h3>
<ul><li>Windows 10 or 11 with Star Citizen</li><li>A tablet or phone on the same Wi-Fi, or a touch monitor on your PC</li></ul>
</section>

<section>
<h2><span class="n">2</span>Installation</h2>
<ol class="steps">
<li>Download the installer <code>Screen-Citizen_…_x64-setup.exe</code> from the project's GitHub page ("Releases").</li>
<li>Run the installer. Windows may say "Windows protected your PC" because the file has no paid signature. Click <b>More info</b>, then <b>Run anyway</b>.</li>
<li>Start <b>Screen Citizen</b>. Windows Firewall asks whether the app may use the network. Allow <b>private networks</b> only.</li>
<li>A window with the panel opens. Drag it to your touch monitor, or leave it on the main screen if you use a tablet.</li>
</ol>
<div class="tip">The panel window does not take focus away from the game: when you tap it, Star Citizen stays active and receives the key.</div>
<h2 style="margin-top:22px"><span class="n">3</span>First steps</h2>
<p>On first start a short assistant welcomes you and guides you through setup in four steps. Open it again any time with the question mark.</p>
${fig('welcome', [['steps', 'Four steps to start', 'l', 40], ['lang', 'Choose language', 'b', 60], ['go', 'Close assistant', 'b', 50]])}
</section>

<section>
<h2><span class="n">4</span>Connect a tablet or phone</h2>
<ol class="steps">
<li>Tap the device icon at the top right.</li>
<li>Scan the QR code with your tablet's or phone's camera. Both devices must be on the same Wi-Fi.</li>
<li>The browser warns the first time ("connection is not private"). That is expected here because your PC created the certificate itself. Choose <b>Advanced → Proceed</b>.</li>
<li>Tip: choose <b>"Add to Home Screen"</b> in the browser menu. The panel then starts like an app in full screen.</li>
</ol>
${fig('connect', [['qr', 'Scan with your camera', 'r', 80], ['fp', 'Fingerprint to check', 'r', 30], ['rotate', 'Sign out all devices', 'r', 60]])}
<div class="warn">Anyone who sees the QR code can use the panel. Do not show it on stream. If it was visible: <b>Create new access key</b>, and the old code stops working.</div>
</section>

<section>
<h2><span class="n">5</span>Import key bindings</h2>
<p>Buttons know their game action (for example "Landing gear"). One click is enough and every button gets the key you set in Star Citizen.</p>
<ol class="steps">
<li>Tap the keyboard icon at the top.</li>
<li>Tap <b>Import now</b>. Screen Citizen finds your <code>actionmaps.xml</code> in the game folder by itself.</li>
<li>Done. The list shows how many keys were updated in which layout.</li>
</ol>
${fig('keys', [['btn', 'One click is enough', 'r', 40], ['result', 'What was updated', 'r', 40], ['other', 'Game installed elsewhere?', 'b', 50]])}
<div class="tip">Changed keys in the game? Just import again. If the game is not in the usual folder, use <b>"Use another file"</b> and pick <code>StarCitizen\\LIVE\\user\\client\\0\\Profiles\\default\\actionmaps.xml</code>.</div>
</section>

<section>
<h2><span class="n">6</span>The interface</h2>
${fig('overview', [
  ['layout', 'Choose layout', [170, 150]], ['tabs', 'Pages', [370, 150]], ['ship', 'Detected ship', [600, 150]],
  ['connect', 'Connect device', [900, 150]], ['help', 'Help', [1125, 150]],
  ['button', 'Tap = press key', 'b', 60], ['key', 'Key in game', [1010, 300]],
])}
<table>
<tr><th>Button type</th><th>How it works</th></tr>
<tr><td>Tap</td><td>A tap sends a short key press.</td></tr>
<tr><td>Hold</td><td>The key stays pressed while your finger is on the button (e.g. free look).</td></tr>
<tr><td>Long press</td><td>One tap holds the key for a fixed time (e.g. autoland, NAV/SCM). Shown as "long".</td></tr>
<tr><td>On/off</td><td>The button lights up after a tap. The game does not report the real state; ⟲ resets the display.</td></tr>
</table>
<p>The dot on the far right shows the connection: green = connected, yellow = connecting, red = disconnected.</p>
</section>

<section>
<h2><span class="n">7</span>Power distribution</h2>
<p>On the <b>Systems</b> page you assign your ship's power segments to weapons, thrusters, shields and coolers.</p>
${fig('power', [
  ['source', 'Values from detected ship', 'r', 60], ['bar', 'Segments in use', 'b', 40], ['resetbtn', 'Reset everything', 'b', 60],
  ['plus', 'More power', 'r', 70], ['minus', 'Less power', 'r', 70], ['column', 'Level of this component', 'r', 140],
])}
<ul>
<li><b>+</b> and <b>−</b> send the game's keys (default: <kbd>F5</kbd>–<kbd>F7</kbd>, with <kbd>Alt</kbd> for less) and count along in the display.</li>
<li>Totals and maximum values come automatically for more than 300 ships, based on the stock loadout (data: Star Citizen Wiki).</li>
<li><b>Important:</b> the game does not report the real state. If the display drifts, tap <b>Reset</b>: game and panel are back to the base distribution.</li>
</ul>
</section>

<section>
<h2><span class="n">8</span>Ship detection</h2>
<p>When you sit down in the pilot seat, Star Citizen writes that into its log file <code>Game.log</code>. Screen Citizen reads along and shows the ship in the top bar.</p>
<ul>
<li>If a layout is assigned to that ship, the panel switches to it automatically. The example layouts "Mining" and "Salvage" are already set up for Prospector, MOLE, Vulture and Reclaimer.</li>
<li>A power module with "Adjust automatically to the detected ship" takes the ship's values right away.</li>
<li>The panel switches to the manufacturer's MFD colours: Drake glows orange, Aegis cyan, Anvil green, Origin champagne, MISC teal, Argo yellow and so on.</li>
<li>When you leave the seat, the name disappears.</li>
</ul>
<div class="tip">Own layout for your ship: open a layout, ✎ Edit, <b>"Copy as new ship"</b>, then search and add your ship under <b>Ships</b>.</div>
<h2 style="margin-top:22px"><span class="n">9</span>Customise with the editor</h2>
<p>Tap ✎. Now you can change everything; <b>Save</b> keeps it. Under <b>MFD colours</b> pick "Automatic (by ship)", a fixed manufacturer or "Custom colours".</p>
${fig('editor', [
  ['colors', 'Name and MFD colours', 'b', 30], ['ships', 'Assign ships', 'b', 40], ['addrow', 'Groups, power module, timers …', 'b', 30],
  ['save', 'Save', 'b', 40], ['handle', 'Drag corner = size', 'r', 40], ['empty', 'Add a new button', 'b', 40], ['cell', 'Drag = move', 'b', 60],
])}
</section>

<section>
<h3>Editing a button</h3>
<p>Tap a button in the editor. The easiest way is to search the <b>game action</b> (e.g. "landing"): key, press type and label are set automatically, and the import keeps the key up to date.</p>
${fig('button-editor', [['action', 'Chosen game action', 'r', 60], ['search', 'Search action', 'r', 60], ['label', 'Label', 'r', 60], ['key', 'Key (without action)', 'r', 60], ['mode', 'Tap, hold or long', 'r', 60]])}
<p>Write keys like this: <kbd>N</kbd>, <kbd>F5</kbd>, <kbd>LAlt+N</kbd>, <kbd>RCtrl+Num5</kbd>. The full list is in <code>docs/layouts.md</code>.</p>
</section>

<section>
<h2><span class="n">10</span>Tools: timers, checklist, notes</h2>
${fig('tools', [['presets', 'Timer with one tap', 'r', 40], ['custom', 'Own duration: 15, 1:30, 2h', 'b', 40], ['running', 'Running – with sound and vibration', 'b', 30], ['checklist', 'Tick off before take-off', 'b', 40], ['notes', 'Notes are kept', 't', 30]])}
<p>Timers keep running when you switch pages or lock the tablet. Checklist and notes are stored on each device. In the editor, <b>＋ Timer</b>, <b>＋ Notes</b> and <b>＋ Checklist</b> add your own.</p>
</section>

<section>
<h2><span class="n">11</span>Security and privacy</h2>
<ul>
<li><b>Encrypted:</b> tablet and PC only talk over TLS 1.3, with a certificate per installation and modern key exchange.</li>
<li><b>Access key:</b> 128 bits, contained in the QR code. After 10 wrong attempts per minute access is blocked.</li>
<li><b>Your network only:</b> requests from the internet are refused, even if a port was opened by mistake.</li>
<li><b>Only buttons from the layout:</b> a device cannot send arbitrary keys.</li>
<li><b>No account, no telemetry, no internet.</b> No personal data is collected.</li>
</ul>
<h2 style="margin-top:22px"><span class="n">12</span>Troubleshooting</h2>
<table>
<tr><th>Problem</th><th>Solution</th></tr>
<tr><td>Tablet cannot reach the panel</td><td>Same Wi-Fi? Firewall prompt for <b>private networks</b> allowed? Guest networks often isolate devices.</td></tr>
<tr><td>"Access key wrong"</td><td>The key was renewed. Scan the QR code again.</td></tr>
<tr><td>Button presses the wrong key</td><td>Import keys (keyboard icon). Without a game action: check the key in the editor.</td></tr>
<tr><td>Game does not react</td><td>Star Citizen must be the active window. If the game runs as administrator, run Screen Citizen as administrator too.</td></tr>
<tr><td>Power display is off</td><td>Tap <b>Reset</b>. The game does not report the real state.</td></tr>
<tr><td>Ship is not detected</td><td>Only the pilot seat counts. If the game is elsewhere, pass the path to <code>Game.log</code> with <code>--game-log</code>.</td></tr>
</table>
<p style="margin-top:20px;font-size:9pt;color:#6a8090">Screen Citizen is free software (GPL-3.0). Ship data: Star Citizen Wiki (api.star-citizen.wiki). ${disclaimerEn}</p>
</section>`,
  },
};
