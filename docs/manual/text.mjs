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
<li>Tastenbelegung importieren</li><li>Die Oberfläche</li><li>Energieverteilung</li><li>Schiffserkennung und Spielgeschehen</li>
<li>Anpassen mit dem Editor und Makros</li><li>Die Handy-Ansicht</li><li>Werkzeuge: Timer, Checkliste, Notizen</li><li>Handel, Mining und Loadout</li><li>Einstellungen</li>
<li>Layouts hinzufügen und teilen</li><li>Sicherheit und Datenschutz</li><li>Hilfe bei Problemen</li>
</ol>
<h2><span class="n">1</span>Was ist Screen Citizen?</h2>
<p class="lead">Screen Citizen macht aus einem Tablet, einem Handy oder einem zweiten Touch-Monitor ein Bedienfeld für Star Citizen. Du tippst auf einen Knopf, und auf dem Spiele-PC wird die passende Taste gedrückt.</p>
<ul>
<li>Knöpfe für Fahrwerk, Flight Ready, Licht, Schilde, Abwehr und vieles mehr</li>
<li>Energieverteilung mit den Werten deines Schiffs</li>
<li>Übernimmt deine Tastenbelegung aus dem Spiel mit einem Klick</li>
<li>Erkennt, in welchem Schiff du bist, und zeigt das passende Layout; zu Fuß das Layout „Zu Fuß“</li>
<li>Zeigt das Spielgeschehen live: Schutzzone, Tode, Quantum-Sprünge, Spielzeit</li>
<li>Eigene Handy-Oberfläche: freies Raster, das du am PC per Drag and Drop gestaltest</li>
<li>Makros: mehrere Tasten mit einem Tipp</li>
<li>Handelsrouten, Erzpreise und Raffinerien (UEX), Ausstattung deines Schiffs</li>
<li>Timer, Startcheckliste, Notizen und ein Overlay für deinen Stream</li>
<li>Kostenlos, Open Source (GPL-3.0), verschlüsselt, ohne Konto</li>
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
<p>Beim ersten Start begrüßt dich ein kurzer Assistent. Er sucht zuerst selbst nach Star Citizen, auf allen Laufwerken. Ein grüner Haken heißt: gefunden. Findet er nichts, tippst du auf <b>Spielordner einstellen</b> und gibst den Ordner an, in dem dein Spiel liegt (z. B. <code>D:\\Games\\StarCitizen</code>). Du öffnest den Assistenten später jederzeit über das Fragezeichen.</p>
${fig('welcome', [['steps', 'Fünf Schritte zum Start', 'l', 40], ['lang', 'Sprache wählen', 'b', 60], ['go', 'Assistent schließen', 'b', 50]])}
</section>

<section>
<h2><span class="n">4</span>Tablet oder Handy verbinden</h2>
<ol class="steps">
<li>Tippe oben rechts auf das Geräte-Symbol.</li>
<li>Scanne den QR-Code mit der Kamera deines Tablets oder Handys. Beide Geräte müssen im selben WLAN sein.</li>
<li>Der Browser warnt beim ersten Mal („Verbindung nicht privat“). Das ist hier normal, denn das Zertifikat hat dein PC selbst erstellt. Wähle <b>Erweitert → Weiter</b>.</li>
<li>Die Warnung wirst du einmal pro Handy los: Öffne im Panel das Zahnrad (<b>Einstellungen</b>) und folge dem Abschnitt <b>„Sicherheitswarnung dauerhaft entfernen“</b>. Du lädst das Zertifikat deines PCs und installierst es; die Schritte für Android und iPhone stehen dort. Es gilt nur für Adressen in deinem Heimnetz.</li>
<li>Danach: Im Browser-Menü <b>„Zum Startbildschirm hinzufügen“</b> wählen. Das Panel startet dann wie eine App im Vollbild. Ein Knopf mit Rahmen-Symbol in der Kopfzeile schaltet auch ohne App auf Vollbild.</li>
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
  ['phone', 'Handy gestalten', [1034, 215]],
])}
<table>
<tr><th>Knopf-Art</th><th>So funktioniert er</th></tr>
<tr><td>Kurz drücken</td><td>Tippen sendet einen kurzen Tastendruck.</td></tr>
<tr><td>Halten</td><td>Die Taste bleibt gedrückt, solange dein Finger auf dem Knopf liegt (z. B. Freie Sicht).</td></tr>
<tr><td>Lang drücken</td><td>Ein Tipp hält die Taste für eine feste Zeit (z. B. Autoland, NAV/SCM). Angezeigt als „lang“.</td></tr>
<tr><td>An/Aus</td><td>Der Knopf leuchtet nach dem Tippen. Das Spiel meldet den echten Zustand nicht; mit ⟲ setzt du die Anzeige zurück.</td></tr>
</table>
<p>Der Punkt ganz rechts zeigt die Verbindung: grün = verbunden, gelb = verbindet, rot = getrennt. Das Handy-Symbol öffnet das Fenster zum Gestalten der Handy-Ansicht (siehe Kapitel 10).</p>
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
<h2><span class="n">8</span>Schiffserkennung und Spielgeschehen</h2>
<p>Star Citizen schreibt laufend in seine Protokolldatei <code>Game.log</code>, zum Beispiel wenn du in ein Schiff steigst. Screen Citizen liest mit und zeigt das Schiff oben in der Leiste.</p>
<ul>
<li>Ist einem Layout das Schiff zugeordnet, wechselt das Panel automatisch dorthin. Die Beispiel-Layouts „Mining“ und „Bergung“ sind schon für Prospector, MOLE, Vulture und Reclaimer eingerichtet. Steigst du aus, wechselt es zum Layout <b>„Zu Fuß“</b> (falls vorhanden).</li>
<li>Ein Power-Modul mit „Automatisch an erkanntes Schiff anpassen“ übernimmt sofort die Werte des Schiffs.</li>
<li>Die Farben des Panels wechseln zu den MFD-Farben des Herstellers: Drake leuchtet orange, Aegis cyan, Anvil grün, Origin champagner, MISC türkis, Argo gelb und so weiter.</li>
</ul>
<div class="tip">Eigenes Layout für dein Schiff: Layout öffnen, ✎ Bearbeiten, <b>„Als neues Schiff kopieren“</b>, dann unter <b>Schiffe</b> dein Schiff suchen und hinzufügen.</div>
</section>

<section>
<h3>Spielgeschehen (Seite „Info“)</h3>
<p>Das Werkzeug <b>Spielgeschehen</b> zeigt live, was die <code>Game.log</code> verrät:</p>
${fig('info', [['ship', 'Schiff oder zu Fuß', 'b', 40], ['chips', 'Schutzzone, überwacht, Gebiet', 'b', 50], ['stats', 'Deine Runde in Zahlen', 'r', 40], ['events', 'Was zuletzt passiert ist', 'l', 30]])}
<p>Nach einem Tod oder wenn dein Schiff zerstört wurde, setzt das Panel die An/Aus-Anzeigen und die Energie zurück, denn im Spiel ist dann auch alles neu. Das lässt sich in den Einstellungen abschalten.</p>
</section>

<section>
<h2><span class="n">9</span>Anpassen mit dem Editor</h2>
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
<h3>Makros: mehrere Tasten mit einem Tipp</h3>
<p>Unter <b>„Danach weitere Tasten (Makro)“</b> hängst du weitere Schritte an. Jeder Schritt hat eine Aktion oder Taste und eine Pause davor. Beispiel im Standard-Layout: <b>Startklar + Freigabe</b> drückt Flight Ready und 3 Sekunden später Landeerlaubnis.</p>
${fig('macro', [['steps', 'Weitere Schritte', 'r', 60], ['wait', 'Pause vor dem Schritt', 'b', 40], ['add', 'Noch eine Taste', 'r', 60]])}
</section>

<section>
<h2><span class="n">10</span>Die Handy-Ansicht</h2>
<p class="lead">Auf dem Handy bekommst du eine eigene Oberfläche: ein freies Raster nur mit Knöpfen, ohne Gruppen und Überschriften. Quer gehalten passt das ganze Raster auf einmal auf den Bildschirm. Wie es aussieht, bestimmst du am PC.</p>
${fig('phone-land', [['menu', 'Menü', [90, 330]], ['dots', 'Seiten: wischen oder tippen', [560, 330]]])}
<ul>
<li><b>Wischen:</b> Nach links oder rechts wischen wechselt die Seite. Die Punkte unten zeigen, wo du bist. Ein Knopf löst erst beim Loslassen aus, du kannst also auch auf einem Knopf ansetzen und wischen.</li>
<li><b>Kopfzeile eingeklappt:</b> Der Platz gehört den Knöpfen. Das Menü unten links klappt Layout-Wahl, Seiten und Einstellungen aus.</li>
<li><b>Hochkant</b> wird das Raster in halber Auflösung von oben nach unten angeordnet.</li>
<li><b>Energie und Werkzeuge</b> gibt es in der klassischen Ansicht: im Menü auf <b>Werkzeuge</b> tippen (wieder zurück mit dem Plus-Symbol).</li>
</ul>
${fig('phone-menu', [['hdr', 'Layout, Seiten, Einstellungen', [457, 330]]])}
</section>

<section>
<h3>Handy gestalten (am PC)</h3>
<p>Tippe in der Kopfzeile auf das Handy-Symbol. Es öffnet sich ein Fenster mit einem leeren 16:9-Raster, so wie ein quer gehaltenes Handy. Solange du nichts gestaltest, werden die Seiten aus deinem PC-Layout abgeleitet. Mit <b>Aus PC-Layout neu erstellen</b> (rechts, ohne Auswahl) beginnst du jederzeit von vorn.</p>
${fig('designer', [
  ['pages', 'Seiten', [470, 125]], ['grid', 'Rastergröße', [215, 125]],
  ['kit', 'Baukasten', [135, 520]],
  ['item', 'Verschieben', [640, 175]], ['handle', 'Größe', 'r', 70],
  ['icons', 'Symbol', 'l', 60], ['colors', 'Farblinie', 'l', 60], ['save', 'Speichern', 't', 40],
])}
<ol class="steps">
<li><b>Baukasten (links):</b> Unter <b>Spielfunktionen</b> suchst du eine Aktion aus dem Spiel (die Namen sind wie im Spiel englisch, z. B. „landing“). Unter <b>Meine Knöpfe</b> liegen die Knöpfe deines PC-Layouts, und <b>Leerer Knopf</b> legt einen neuen an. Zieh den Eintrag auf das Raster, oder tippe ihn an: Dann landet er an der ersten freien Stelle. Ist die Stelle besetzt, rutscht er zur nächsten freien.</li>
<li><b>Raster (Mitte):</b> Knopf anklicken wählt ihn, Ziehen verschiebt, die Ecke vergrößert, <kbd>Entf</kbd> löscht. Oben stellst du das Raster ein: <b>Grob</b> (12 Spalten), <b>Normal</b> (16) oder <b>Fein</b> (24). Beim Wechsel rechnet alles mit. Mit <b>＋</b> legst du weitere Seiten an.</li>
<li><b>Knopf bearbeiten (rechts):</b> Beschriftung, <b>Symbol</b> (56 mitgelieferte Linien-Symbole oder ein eigenes Emoji), <b>Farblinie oben</b> und Größe. Die Farbe ist nur die feine Linie am oberen Rand und standardmäßig aus. Unter <b>Taste &amp; Aktion ändern</b> stellst du Taste, Drück-Art und Makro ein.</li>
<li><b>Speichern</b> übernimmt alles. Das Handy zeigt es sofort.</li>
</ol>
<div class="tip">Wählst du aus den Spielfunktionen, setzt Screen Citizen passend zur Aktion ein Symbol (zum Beispiel Fahrwerk, Schilde oder Licht). Du kannst es jederzeit ändern oder auf <b>Keins</b> stellen.</div>
</section>

<section>
<h2><span class="n">11</span>Werkzeuge: Timer, Checkliste, Notizen</h2>
${fig('tools', [['presets', 'Timer mit einem Tipp', 'r', 40], ['custom', 'Eigene Dauer: 15, 1:30, 2h', 'b', 40], ['running', 'Läuft – mit Ton und Vibration', 'b', 30], ['checklist', 'Abhaken vor dem Start', 'b', 40], ['notes', 'Notizen bleiben gespeichert', 't', 30]])}
<p>Timer laufen weiter, auch wenn du die Seite wechselst oder das Tablet sperrst. Checkliste und Notizen werden auf dem jeweiligen Gerät gespeichert. Im Editor fügst du mit <b>＋ Timer</b>, <b>＋ Notizen</b> und <b>＋ Checkliste</b> eigene hinzu.</p>
</section>

<section>
<h2><span class="n">12</span>Handel, Mining und Loadout</h2>
<p>Drei Werkzeuge helfen beim Geldverdienen. Die Preise kommen von <b>UEX</b> (uexcorp.space), einer kostenlosen Datenbank, in die Spieler Preise eintragen. Sie werden direkt auf deinem Tablet geladen und alle 15 Minuten aufgefrischt.</p>
${fig('trade', [['form', 'Laderaum und Budget', [900, 150]], ['route', 'Wo kaufen, wo verkaufen', 'b', 70], ['profit', 'Gewinn für deine Ladung', [560, 150]]])}
<p><b>Handel</b> rechnet die besten Routen für deinen Laderaum aus. Ist dein Schiff erkannt, steht die Frachtgröße schon drin. Mit <b>System</b> grenzt du auf Stanton, Pyro oder Nyx ein.</p>
</section>

<section>
${fig('mining', [['ore', 'Erz wählen', [470, 148]], ['value', 'Wert deiner Ladung', [820, 190]], ['refineries', 'Raffinerie mit Bonus', 'b', 40], ['sells', 'Beste Verkaufsorte', 'b', 80]])}
<p><b>Raffinerie</b> (im Layout „Mining“): Tippe auf ein Erz. Du siehst, was deine Ladung wert ist, welche Raffinerie den besten Bonus gibt und wo du das Material am teuersten verkaufst.</p>
</section>

<section>
${fig('loadout', [['stats', 'Werte des Schiffs', 'b', 30], ['parts', 'Serienausstattung', 't', 30]])}
<p><b>Loadout</b> zeigt Kraftwerk, Schilde, Kühler, Quantumantrieb, Waffen und Werte des erkannten Schiffs (Serienausstattung, Daten: Star Citizen Wiki).</p>
</section>

<section>
<h2><span class="n">13</span>Einstellungen</h2>
<p>Das Zahnrad oben öffnet die Einstellungen. Bedienung und Anzeige gelten nur für das Gerät, auf dem du sie änderst. So kann das Tablet vibrieren und das Handy nicht.</p>
${fig('settings', [['folder', 'Spielordner prüfen oder ändern', 'r', 40], ['touch', 'Vibration, Ton, Bildschirm an', 'r', 40], ['display', 'Helligkeit, Nachtmodus, Sprache', 'r', 40]])}
<ul>
<li><b>Bildschirm bleibt an:</b> Das Tablet geht während des Spielens nicht in den Standby.</li>
<li><b>Knopfgröße:</b> klein, mittel oder groß, pro Gerät. <b>Nur Knöpfe auf diesem Gerät</b> blendet Handel, Mining, Timer usw. aus. <b>Handy: klassische Ansicht</b> zeigt am Handy statt der Handy-Oberfläche die normale Ansicht mit Energie und Werkzeugen.</li>
<li><b>Helligkeit</b> und <b>Nachtmodus</b>: dunkler oder rot, damit das Tablet im dunklen Zimmer nicht blendet.</li>
<li><b>Stream-Overlay (OBS):</b> Kopiere die Adresse und füge in OBS eine <b>Browserquelle</b> mit dieser Adresse hinzu. Sie zeigt das Spielgeschehen mit durchsichtigem Hintergrund. Am besten Breite 420 und Höhe 600. Diese Adresse kann nur zuschauen, keine Tasten drücken. Trotzdem nicht im Stream zeigen; mit <b>Neue Adresse</b> wird die alte ungültig.</li>
</ul>
</section>

<section>
<h2><span class="n">14</span>Layouts hinzufügen und teilen</h2>
<p>In der Layout-Auswahl ganz unten steht <b>„＋ Layout hinzufügen …“</b>. Dort findest du fertige Vorlagen, ein leeres Layout und das Feld für einen Code von Freunden.</p>
${fig('library', [['cards', 'Vorlage antippen = hinzufügen', 'b', 30], ['code', 'Code von Freunden einfügen', 't', 30]])}
<p>Dein eigenes Layout teilst du im Editor mit <b>Teilen</b>: Du bekommst einen Code (beginnt mit <code>SC1:</code>), den du z. B. per Discord schickst, oder eine Datei. Der Code enthält nur das Layout, keine Zugangsschlüssel.</p>
</section>

<section>
<h2><span class="n">15</span>Sicherheit und Datenschutz</h2>
<ul>
<li><b>Verschlüsselt:</b> Tablet und PC sprechen nur über TLS 1.3 miteinander, mit einem eigenen Zertifikat pro Installation und modernem Schlüsselaustausch. Das Zertifikat stammt von einer kleinen Zertifizierungsstelle auf deinem PC, die nur für Adressen im Heimnetz gilt.</li>
<li><b>Zugangsschlüssel:</b> 128 Bit, steckt im QR-Code. Nach 10 falschen Versuchen pro Minute wird gesperrt.</li>
<li><b>Nur dein Netzwerk:</b> Zugriffe aus dem Internet werden abgewiesen, auch wenn ein Port versehentlich freigegeben ist.</li>
<li><b>Nur Knöpfe aus dem Layout:</b> Ein Gerät kann keine beliebigen Tasten senden.</li>
<li><b>Kein Konto, keine Telemetrie.</b> Es werden keine persönlichen Daten erhoben. Ins Internet gehen nur die Werkzeuge Handel und Mining, um öffentliche Preise von UEX zu laden.</li>
</ul>
<h2 style="margin-top:22px"><span class="n">16</span>Hilfe bei Problemen</h2>
<table>
<tr><th>Problem</th><th>Lösung</th></tr>
<tr><td>Tablet findet das Panel nicht</td><td>Selbes WLAN? Firewall-Abfrage für <b>Private Netzwerke</b> erlaubt? Gast-WLANs trennen Geräte oft voneinander.</td></tr>
<tr><td>„Zugangsschlüssel falsch“</td><td>Der Schlüssel wurde erneuert. QR-Code neu scannen.</td></tr>
<tr><td>Knopf drückt die falsche Taste</td><td>Tasten importieren (Tastatur-Symbol). Ohne Spielaktion: Taste im Editor prüfen.</td></tr>
<tr><td>Spiel reagiert nicht</td><td>Star Citizen muss das aktive Fenster sein. Läuft das Spiel als Administrator, Screen Citizen ebenfalls als Administrator starten.</td></tr>
<tr><td>Energie-Anzeige stimmt nicht</td><td><b>Zurücksetzen</b> tippen. Das Spiel meldet den echten Stand nicht.</td></tr>
<tr><td>Schiff wird nicht erkannt</td><td>Einstellungen öffnen: Steht beim Spielordner „Gefunden“? Wenn nicht, den Ordner deines Spiels eintragen. Die Erkennung kann sich mit Spiel-Updates ändern.</td></tr>
<tr><td>Handel/Mining zeigt nichts</td><td>Das Gerät braucht Internet. Mit <b>Aktualisieren</b> neu laden.</td></tr>
</table>
<p style="margin-top:20px;font-size:9pt;color:#6a8090">Screen Citizen ist frei (GPL-3.0). Schiffsdaten: Star Citizen Wiki (api.star-citizen.wiki). Preise: UEX (uexcorp.space). ${disclaimerDe}</p>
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
<li>Import key bindings</li><li>The interface</li><li>Power distribution</li><li>Ship detection and game activity</li>
<li>Customise with the editor, macros</li><li>The phone view</li><li>Tools: timers, checklist, notes</li><li>Trading, mining and loadout</li><li>Settings</li>
<li>Add and share layouts</li><li>Security and privacy</li><li>Troubleshooting</li>
</ol>
<h2><span class="n">1</span>What is Screen Citizen?</h2>
<p class="lead">Screen Citizen turns a tablet, a phone or a second touch monitor into a control panel for Star Citizen. You tap a button, and the matching key is pressed on your gaming PC.</p>
<ul>
<li>Buttons for landing gear, Flight Ready, lights, shields, countermeasures and much more</li>
<li>Power distribution with your ship's values</li>
<li>Imports your key bindings from the game in one click</li>
<li>Detects which ship you are in and shows the matching layout; on foot the "On foot" layout</li>
<li>Shows game activity live: armistice zone, deaths, quantum jumps, play time</li>
<li>Own phone interface: a free grid you design on the PC with drag and drop</li>
<li>Macros: several keys with one tap</li>
<li>Trade routes, ore prices and refineries (UEX), your ship's loadout</li>
<li>Timers, pre-flight checklist, notes and an overlay for your stream</li>
<li>Free, open source (GPL-3.0), encrypted, no account</li>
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
<p>On first start a short assistant welcomes you. It first looks for Star Citizen by itself, on all drives. A green tick means: found. If nothing is found, tap <b>Set game folder</b> and enter the folder your game is in (e.g. <code>D:\\Games\\StarCitizen</code>). Open the assistant again any time with the question mark.</p>
${fig('welcome', [['steps', 'Five steps to start', 'l', 40], ['lang', 'Choose language', 'b', 60], ['go', 'Close assistant', 'b', 50]])}
</section>

<section>
<h2><span class="n">4</span>Connect a tablet or phone</h2>
<ol class="steps">
<li>Tap the device icon at the top right.</li>
<li>Scan the QR code with your tablet's or phone's camera. Both devices must be on the same Wi-Fi.</li>
<li>The browser warns the first time ("connection is not private"). That is expected here because your PC created the certificate itself. Choose <b>Advanced → Proceed</b>.</li>
<li>You get rid of the warning once per phone: open the gear (<b>Settings</b>) in the panel and follow <b>"Remove the security warning for good"</b>. You download your PC's certificate and install it; the steps for Android and iPhone are listed there. It only applies to addresses in your home network.</li>
<li>Then choose <b>"Add to Home Screen"</b> in the browser menu. The panel starts like an app in full screen. A button with a frame icon in the header also switches to full screen without the app.</li>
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
  ['phone', 'Design phone view', [1034, 215]],
])}
<table>
<tr><th>Button type</th><th>How it works</th></tr>
<tr><td>Tap</td><td>A tap sends a short key press.</td></tr>
<tr><td>Hold</td><td>The key stays pressed while your finger is on the button (e.g. free look).</td></tr>
<tr><td>Long press</td><td>One tap holds the key for a fixed time (e.g. autoland, NAV/SCM). Shown as "long".</td></tr>
<tr><td>On/off</td><td>The button lights up after a tap. The game does not report the real state; ⟲ resets the display.</td></tr>
</table>
<p>The dot on the far right shows the connection: green = connected, yellow = connecting, red = disconnected. The phone icon opens the window for designing the phone view (see chapter 10).</p>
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
<h2><span class="n">8</span>Ship detection and game activity</h2>
<p>Star Citizen keeps writing into its log file <code>Game.log</code>, for example when you board a ship. Screen Citizen reads along and shows the ship in the top bar.</p>
<ul>
<li>If a layout is assigned to that ship, the panel switches to it automatically. The example layouts "Mining" and "Salvage" are already set up for Prospector, MOLE, Vulture and Reclaimer. When you leave, it switches to the <b>"On foot"</b> layout (if you have it).</li>
<li>A power module with "Adjust automatically to the detected ship" takes the ship's values right away.</li>
<li>The panel switches to the manufacturer's MFD colours: Drake glows orange, Aegis cyan, Anvil green, Origin champagne, MISC teal, Argo yellow and so on.</li>
</ul>
<div class="tip">Own layout for your ship: open a layout, ✎ Edit, <b>"Copy as new ship"</b>, then search and add your ship under <b>Ships</b>.</div>
</section>

<section>
<h3>Game activity ("Info" page)</h3>
<p>The <b>Game activity</b> tool shows live what <code>Game.log</code> tells:</p>
${fig('info', [['ship', 'Ship or on foot', 'b', 40], ['chips', 'Armistice, monitored, area', 'b', 50], ['stats', 'Your session in numbers', 'r', 40], ['events', 'What happened last', 'l', 30]])}
<p>After a death or when your ship was destroyed, the panel resets the on/off displays and the power, because everything is fresh in the game too. You can turn this off in the settings.</p>
</section>

<section>
<h2><span class="n">9</span>Customise with the editor</h2>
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
<h3>Macros: several keys with one tap</h3>
<p>Under <b>"Then press more keys (macro)"</b> you add more steps. Each step has an action or key and a pause before it. Example in the default layout: <b>Ready + clearance</b> presses Flight Ready and requests landing 3 seconds later.</p>
${fig('macro', [['steps', 'More steps', 'r', 60], ['wait', 'Pause before the step', 'b', 40], ['add', 'One more key', 'r', 60]])}
</section>

<section>
<h2><span class="n">10</span>The phone view</h2>
<p class="lead">On your phone you get an interface of its own: a free grid with buttons only, without groups and headings. Held sideways, the whole grid fits on the screen at once. You decide how it looks on the PC.</p>
${fig('phone-land', [['menu', 'Menu', [90, 330]], ['dots', 'Pages: swipe or tap', [560, 330]]])}
<ul>
<li><b>Swipe:</b> swiping left or right changes the page. The dots at the bottom show where you are. A button fires when you lift your finger, so you can start on a button and swipe.</li>
<li><b>Header folded away:</b> the space belongs to the buttons. The menu at the bottom left shows layout choice, pages and settings.</li>
<li><b>In portrait</b> the grid is shown at half resolution, laid out from top to bottom.</li>
<li><b>Power and tools</b> are in the classic view: tap <b>Tools</b> in the menu (back with the plus icon).</li>
</ul>
${fig('phone-menu', [['hdr', 'Layout, pages, settings', [457, 330]]])}
</section>

<section>
<h3>Design the phone view (on the PC)</h3>
<p>Tap the phone icon in the header. A window opens with an empty 16:9 grid, like a phone held sideways. As long as you design nothing, the pages are derived from your PC layout. <b>Rebuild from PC layout</b> (on the right, with nothing selected) starts over at any time.</p>
${fig('designer', [
  ['pages', 'Pages', [470, 125]], ['grid', 'Grid size', [215, 125]],
  ['kit', 'Toolbox', [135, 520]],
  ['item', 'Move', [640, 175]], ['handle', 'Size', 'r', 70],
  ['icons', 'Icon', 'l', 60], ['colors', 'Colour line', 'l', 60], ['save', 'Save', 't', 40],
])}
<ol class="steps">
<li><b>Toolbox (left):</b> under <b>Game functions</b> you search an action from the game (e.g. "landing"). Under <b>My buttons</b> are the buttons of your PC layout, and <b>Blank button</b> creates a new one. Drag the entry onto the grid, or tap it: it lands on the first free spot. If the spot is taken, it moves to the nearest free one.</li>
<li><b>Grid (middle):</b> click a button to select it, drag to move, drag the corner to resize, <kbd>Del</kbd> deletes. At the top you set the grid: <b>Coarse</b> (12 columns), <b>Normal</b> (16) or <b>Fine</b> (24). Everything is converted when you switch. <b>＋</b> adds more pages.</li>
<li><b>Edit button (right):</b> label, <b>icon</b> (56 built-in line icons or an emoji of your own), <b>colour line on top</b> and size. The colour is just the thin line along the top edge and is off by default. <b>Change key &amp; action</b> sets key, press type and macro.</li>
<li><b>Save</b> applies everything. The phone shows it right away.</li>
</ol>
<div class="tip">If you choose from the game functions, Screen Citizen picks a matching icon for the action (for example landing gear, shields or lights). You can change it any time or set it to <b>None</b>.</div>
</section>

<section>
<h2><span class="n">11</span>Tools: timers, checklist, notes</h2>
${fig('tools', [['presets', 'Timer with one tap', 'r', 40], ['custom', 'Own duration: 15, 1:30, 2h', 'b', 40], ['running', 'Running – with sound and vibration', 'b', 30], ['checklist', 'Tick off before take-off', 'b', 40], ['notes', 'Notes are kept', 't', 30]])}
<p>Timers keep running when you switch pages or lock the tablet. Checklist and notes are stored on each device. In the editor, <b>＋ Timer</b>, <b>＋ Notes</b> and <b>＋ Checklist</b> add your own.</p>
</section>

<section>
<h2><span class="n">12</span>Trading, mining and loadout</h2>
<p>Three tools help you earn money. Prices come from <b>UEX</b> (uexcorp.space), a free database where players report prices. They are loaded right on your tablet and refreshed every 15 minutes.</p>
${fig('trade', [['form', 'Cargo and budget', [900, 150]], ['route', 'Where to buy, where to sell', 'b', 70], ['profit', 'Profit for your load', [560, 150]]])}
<p><b>Trade</b> works out the best routes for your cargo hold. If your ship is detected, its cargo size is already filled in. <b>System</b> narrows it to Stanton, Pyro or Nyx.</p>
</section>

<section>
${fig('mining', [['ore', 'Choose ore', [470, 148]], ['value', 'Value of your load', [820, 190]], ['refineries', 'Refinery with bonus', 'b', 40], ['sells', 'Best places to sell', 'b', 80]])}
<p><b>Refinery</b> (in the "Mining" layout): tap an ore. You see what your load is worth, which refinery gives the best bonus and where the material sells for most.</p>
</section>

<section>
${fig('loadout', [['stats', 'Ship stats', 'b', 30], ['parts', 'Stock components', 't', 30]])}
<p><b>Loadout</b> shows power plant, shields, coolers, quantum drive, weapons and stats of the detected ship (stock loadout, data: Star Citizen Wiki).</p>
</section>

<section>
<h2><span class="n">13</span>Settings</h2>
<p>The gear at the top opens the settings. Controls and display only apply to the device you change them on, so the tablet can vibrate and the phone not.</p>
${fig('settings', [['folder', 'Check or change game folder', 'r', 40], ['touch', 'Vibration, sound, screen on', 'r', 40], ['display', 'Brightness, night mode, language', 'r', 40]])}
<ul>
<li><b>Keep screen on:</b> the tablet does not go to sleep while you play.</li>
<li><b>Button size:</b> small, medium or large, per device. <b>Buttons only on this device</b> hides trade, mining, timers etc. <b>Phone: classic view</b> shows the normal view with power and tools on the phone instead of the phone interface.</li>
<li><b>Brightness</b> and <b>night mode</b>: darker or red, so the tablet does not dazzle in a dark room.</li>
<li><b>Stream overlay (OBS):</b> copy the address and add a <b>Browser source</b> with it in OBS. It shows game activity with a transparent background. Width 420 and height 600 work well. This address can only watch, never press keys. Still, do not show it on stream; <b>New address</b> makes the old one invalid.</li>
</ul>
</section>

<section>
<h2><span class="n">14</span>Add and share layouts</h2>
<p>At the bottom of the layout list is <b>"＋ Add layout …"</b>. There you find ready-made templates, an empty layout and a field for a code from friends.</p>
${fig('library', [['cards', 'Tap a template = add it', 'b', 30], ['code', 'Paste a code from friends', 't', 30]])}
<p>Share your own layout in the editor with <b>Share</b>: you get a code (starting with <code>SC1:</code>) to send e.g. on Discord, or a file. The code contains only the layout, no access keys.</p>
</section>

<section>
<h2><span class="n">15</span>Security and privacy</h2>
<ul>
<li><b>Encrypted:</b> tablet and PC only talk over TLS 1.3, with a certificate per installation and modern key exchange. The certificate comes from a small certificate authority on your PC that only applies to addresses in your home network.</li>
<li><b>Access key:</b> 128 bits, contained in the QR code. After 10 wrong attempts per minute access is blocked.</li>
<li><b>Your network only:</b> requests from the internet are refused, even if a port was opened by mistake.</li>
<li><b>Only buttons from the layout:</b> a device cannot send arbitrary keys.</li>
<li><b>No account, no telemetry.</b> No personal data is collected. Only the trading and mining tools go online, to load public prices from UEX.</li>
</ul>
<h2 style="margin-top:22px"><span class="n">16</span>Troubleshooting</h2>
<table>
<tr><th>Problem</th><th>Solution</th></tr>
<tr><td>Tablet cannot reach the panel</td><td>Same Wi-Fi? Firewall prompt for <b>private networks</b> allowed? Guest networks often isolate devices.</td></tr>
<tr><td>"Access key wrong"</td><td>The key was renewed. Scan the QR code again.</td></tr>
<tr><td>Button presses the wrong key</td><td>Import keys (keyboard icon). Without a game action: check the key in the editor.</td></tr>
<tr><td>Game does not react</td><td>Star Citizen must be the active window. If the game runs as administrator, run Screen Citizen as administrator too.</td></tr>
<tr><td>Power display is off</td><td>Tap <b>Reset</b>. The game does not report the real state.</td></tr>
<tr><td>Ship is not detected</td><td>Open the settings: does the game folder say "Found"? If not, enter your game's folder. Detection may change with game updates.</td></tr>
<tr><td>Trade/mining shows nothing</td><td>The device needs internet. Tap <b>Refresh</b>.</td></tr>
</table>
<p style="margin-top:20px;font-size:9pt;color:#6a8090">Screen Citizen is free software (GPL-3.0). Ship data: Star Citizen Wiki (api.star-citizen.wiki). Prices: UEX (uexcorp.space). ${disclaimerEn}</p>
</section>`,
  },
};
