// Texte der Anleitung. Jede Sprache baut ihr HTML selbst, damit Satzbau und Bilder passen.
const disclaimerDe = 'Unabhängiges, inoffizielles Fan-Projekt. Von Roberts Space Industries und Cloud Imperium Games weder empfohlen noch unterstützt. Star Citizen® ist eine Marke von Cloud Imperium Rights LLC.';
const disclaimerEn = 'Independent, unofficial fan project. Neither endorsed nor supported by Roberts Space Industries or Cloud Imperium Games. Star Citizen® is a trademark of Cloud Imperium Rights LLC.';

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
<li>Tastenbelegung importieren</li><li>Mit dem Spiel verbinden</li><li>So ist es aufgebaut: gestalten am PC, spielen am Handy</li><li>Die Oberfläche gestalten</li><li>Energieverteilung</li>
<li>Layout-Einstellungen und eigene Presets</li><li>Schiffserkennung und Spielgeschehen</li><li>Knöpfe bearbeiten und Makros</li><li>Zusatzfunktionen am PC</li>
<li>Einstellungen</li><li>Layouts hinzufügen und teilen</li><li>Sicherheit und Datenschutz</li><li>Hilfe bei Problemen</li>
</ol>
<h2><span class="n">1</span>Was ist Screen Citizen?</h2>
<p class="lead">Screen Citizen macht aus einem Tablet, einem Handy oder einem zweiten Touch-Monitor ein Bedienfeld für Star Citizen. Du tippst auf einen Knopf, und auf dem Spiele-PC passiert es: direkt im Spiel oder über die passende Taste.</p>
<ul>
<li>Knöpfe für Fahrwerk, Flight Ready, Licht, Schilde, Abwehr und vieles mehr</li>
<li>Energieverteilung mit allen Systemen und Werten deines Schiffs, als eigene Seite auf dem Handy</li>
<li>Übernimmt deine Tastenbelegung aus dem Spiel mit einem Klick</li>
<li>Auf Wunsch offiziell mit dem Spiel verbunden: Knöpfe zeigen den echten Zustand, dazu Live-Anzeigen für Schilde, Treibstoff, Warnungen und mehr</li>
<li>Erkennt, ob du im Schiff oder zu Fuß bist, und springt am Handy von selbst zur passenden Seite; für Schiffe mit eigenem Layout wechselt auch das Layout</li>
<li>Gestaltet wird <b>nur am PC</b>: ein freies Raster, das du per Drag and Drop baust. Handy und Tablet zeigen es genau so</li>
<li>Eigene Presets: deinen Stand sichern und jederzeit wiederherstellen</li>
<li>Am PC zusätzlich: Handelsrouten, Erzpreise und Raffinerien (UEX), Ausstattung deines Schiffs, Spielgeschehen, Timer, Checkliste, Notizen und ein Overlay für deinen Stream</li>
<li>Kostenlos, Open Source (GPL-3.0), verschlüsselt, ohne Konto</li>
</ul>
<div class="tip"><b>Fair Play:</b> Screen Citizen drückt Tasten wie deine Tastatur und nutzt, wenn du willst, die offizielle Schnittstelle des Spiels. Jede Aktion löst du selbst mit einem Knopf aus. Es liest keinen Spielspeicher und verändert keine Spieldateien. Ohne diese Verbindung werden nur zwei Textdateien gelesen, die das Spiel selbst schreibt: <code>Game.log</code> (für die Schiffserkennung) und <code>actionmaps.xml</code> (deine Tastenbelegung).</div>
<p><b>Du brauchst:</b> Windows 10 oder 11 mit Star Citizen und ein Tablet oder Handy im selben WLAN (oder einen Touch-Monitor am PC).</p>
</section>

<section>
<h2><span class="n">2</span>Installation</h2>
<ol class="steps">
<li>Lade den Installer <code>Screen-Citizen_…_x64-setup.exe</code> von der GitHub-Seite des Projekts herunter (Bereich „Releases“).</li>
<li>Starte den Installer. Windows zeigt eventuell „Der Computer wurde durch Windows geschützt“, weil die Datei nicht kostenpflichtig signiert ist. Klicke auf <b>Weitere Informationen</b> und dann auf <b>Trotzdem ausführen</b>.</li>
<li>Starte <b>Screen Citizen</b>. Die Windows-Firewall fragt, ob die App im Netzwerk erreichbar sein darf. Erlaube nur <b>Private Netzwerke</b>.</li>
<li>Es öffnet sich das Fenster der Desktop-App. Hier gestaltest du alles; gespielt wird auf dem Handy oder Tablet.</li>
</ol>
<div class="tip">Ein Touch-Monitor am PC funktioniert genauso wie ein Tablet: Öffne darauf im Browser die Adresse, die der Dialog „Gerät verbinden“ zeigt.</div>
<h2 style="margin-top:22px"><span class="n">3</span>Erste Schritte</h2>
<p>Beim ersten Start begrüßt dich ein kurzer Assistent. Er sucht zuerst selbst nach Star Citizen, auf allen Laufwerken. Ein grüner Haken heißt: gefunden. Findet er nichts, tippst du auf <b>Spielordner einstellen</b> und gibst den Ordner an, in dem dein Spiel liegt (z. B. <code>D:\\Games\\StarCitizen</code>). Du öffnest den Assistenten später jederzeit über das Fragezeichen.</p>
${fig('welcome', [['steps', 'Fünf Schritte zum Start', 'l', 40], ['lang', 'Sprache wählen', 'b', 60], ['go', 'Assistent schließen', 'b', 50]])}
</section>

<section>
<h2><span class="n">4</span>Tablet oder Handy verbinden</h2>
<ol class="steps">
<li>Klicke in der Desktop-App auf die Karte <b>Gerät verbinden</b>.</li>
<li>Scanne den QR-Code mit der Kamera deines Tablets oder Handys. Beide Geräte müssen im selben WLAN sein.</li>
<li>Der Browser warnt beim ersten Mal („Verbindung nicht privat“). Das ist hier normal, denn das Zertifikat hat dein PC selbst erstellt. Wähle <b>Erweitert → Weiter</b>.</li>
<li>Die Warnung wirst du einmal pro Handy los: Im selben Dialog klappt <b>„Sicherheitswarnung dauerhaft entfernen“</b> die Schritte für Android und iPhone auf. Du lädst das Zertifikat deines PCs (ein eigener QR-Code führt direkt dorthin) und installierst es. Es gilt nur für Adressen in deinem Heimnetz.</li>
<li>Danach: Im Browser-Menü <b>„Zum Startbildschirm hinzufügen“</b> wählen. Das Panel startet dann wie eine App im Vollbild. Der Knopf unten rechts schaltet auch ohne App auf Vollbild.</li>
</ol>
${fig('connect', [['qr', 'Mit der Kamera scannen', 'r', 80], ['fp', 'Fingerabdruck zur Kontrolle', 'r', 30], ['cert', 'Warnung dauerhaft entfernen', 'l', 40]])}
<div class="warn">Wer den QR-Code sieht, kann das Panel benutzen. Zeige ihn nicht im Stream. Ist er doch zu sehen gewesen: Im Dialog „Gerät verbinden“ ganz unten auf <b>Neuen Zugangsschlüssel erzeugen</b> klicken, dann ist der alte Code wertlos.</div>
</section>

<section>
<h2><span class="n">5</span>Tastenbelegung importieren</h2>
<p>Die Knöpfe kennen die Aktion im Spiel (zum Beispiel „Fahrwerk“). Ein Klick reicht, und jeder Knopf bekommt die Taste, die du in Star Citizen eingestellt hast.</p>
<ol class="steps">
<li>Klicke auf die Karte <b>Tastenbelegung importieren</b>.</li>
<li>Klicke auf <b>Jetzt importieren</b>. Screen Citizen findet deine <code>actionmaps.xml</code> im Spielordner selbst.</li>
<li>Fertig. Die Liste zeigt, wie viele Tasten in welchem Layout angepasst wurden.</li>
</ol>
${fig('keys', [['btn', 'Ein Klick genügt', 'r', 40], ['result', 'Was angepasst wurde', 'r', 40], ['other', 'Spiel woanders installiert?', 'b', 50]])}
<div class="tip">Hast du im Spiel Tasten geändert? Danach einfach noch einmal importieren. Liegt das Spiel nicht im üblichen Ordner, wähle unter <b>„Andere Datei verwenden“</b> die Datei <code>StarCitizen\\LIVE\\user\\client\\0\\Profiles\\default\\actionmaps.xml</code> aus.</div>
</section>

<section>
<h2><span class="n">6</span>Mit dem Spiel verbinden</h2>
<p class="lead">Star Citizen kann Programmen auf deinem PC offiziell sagen, was im Spiel los ist. Das ist freiwillig und einmal eingerichtet. Ohne Verbindung läuft alles über Tasten weiter.</p>
<ol class="steps">
<li>Im Spiel: Optionen → <b>Comms, FOIP, VR &amp; Head Tracking</b>, ganz nach unten. <b>Game Telemetry</b> auf „Yes“ stellen.</li>
<li><b>Local Services Access</b> auf „Local Only“ lassen.</li>
<li><b>Game Telemetry Actions</b> auf „Yes“ stellen, damit Knöpfe direkt im Spiel wirken.</li>
<li>Auf <b>Game Telemetry Passphrase</b> klicken (kopiert sie). In Screen Citizen auf die Karte <b>Mit dem Spiel verbinden</b> klicken, einfügen, <b>Verbinden</b>.</li>
</ol>
${fig('sdk', [['state', 'Verbunden: Schiff und Schalter', 'r', 20], ['form', 'Passphrase einfügen', 'r', 20]])}
<ul>
<li><b>Echter Zustand:</b> Knöpfe für Fahrwerk, Licht, Strom, Schilde und Flughilfen leuchten so, wie es im Spiel wirklich ist. Unten links am Handy steht dann <b>LIVE</b>.</li>
<li><b>Direkte Knöpfe:</b> Was das Spiel direkt annimmt, wirkt auch, wenn gerade ein anderes Fenster vorn ist. Alles andere läuft weiter über die Taste.</li>
<li><b>Passendes Layout:</b> Beim Mining, Bergen oder Scannen kann das Layout von selbst wechseln und danach zurück (Kapitel 10).</li>
</ul>
<div class="tip">Die Passphrase bleibt auf deinem PC. Spieldaten sehen nur dieser PC und deine verbundenen Geräte, sie gehen nicht ins Internet und erscheinen nicht im Stream-Overlay. <b>Trennen</b> löscht die Passphrase.</div>
</section>

<section>
<h3>Live-Anzeigen</h3>
<p>Ist das Spiel verbunden, zeigt das Handy auch Werte: Schilde, Hülle, Treibstoff, Quantum, Warnungen, Auftrag, Flug (Tempo, Höhe, Boost, NAV/SCM), Abwehr (Täusch- und Störkörper), Vitalwerte und Ort. Du findest sie im Gestalter unter <b>Anzeigen</b> und ziehst sie auf das Raster. <b>Fertige Statusseite fürs Schiff</b> legt eine ganze Seite auf einmal an. Anzeigen lösen nie etwas aus.</p>
${fig('shows', [['whole', 'Fertige Seite anlegen', 'r', 60], ['list', 'Oder einzeln ziehen', 'r', 60]])}
${fig('phone-status', [['live', 'Echte Daten', 'r', 40]])}
</section>

<section>
<h2><span class="n">7</span>So ist es aufgebaut: gestalten am PC, spielen am Handy</h2>
<p class="lead">Es gibt genau eine Stelle zum Ändern: die Desktop-App am PC. Handy und Tablet zeigen nur die fertige Oberfläche, dazu einen Vollbild-Knopf. So gibt es nie zwei verschiedene Stände.</p>
${fig('overview', [
  ['layout', 'Aktives Layout wählen', 'b', 50], ['ship', 'Erkanntes Schiff', [860, 80]],
  ['settings', 'Einstellungen', [1010, 135]], ['help', 'Hilfe', [1200, 80]], ['dot', 'Verbindung', [1180, 190]],
  ['design', 'Oberfläche gestalten', [212, 300]], ['library', 'Layout hinzufügen', [426, 360]], ['keys', 'Tasten importieren', [640, 300]], ['connect', 'Gerät verbinden', [854, 360]], ['sdk', 'Mit dem Spiel verbinden', [1068, 300]],
  ['tabs', 'Zusatzfunktionen', [640, 430]],
])}
<ul>
<li><b>Aktives Layout:</b> Das Layout oben links gilt für <b>alle</b> Geräte. Wechselst du es am PC, wechselt es sofort auch am Handy und am Tablet. Beim Speichern wird das gespeicherte Layout automatisch das aktive.</li>
<li><b>Editoren (oben):</b> Oberfläche gestalten, Layouts hinzufügen, Tastenbelegung importieren, Gerät verbinden, mit dem Spiel verbinden.</li>
<li><b>Zusatzfunktionen (unten):</b> Handelsrouten, Erz und Raffinerie, Schiffsdaten, Spielgeschehen, Timer, Notizen, Checkliste (Kapitel 13).</li>
<li>Der Punkt oben rechts zeigt die Verbindung: grün = verbunden, gelb = verbindet, rot = getrennt.</li>
</ul>
</section>

<section>
<h3>Am Handy und Tablet</h3>
${fig('phone-foot', [['dots', 'Zu Fuß · Im Schiff · Energie', 'r', 40]])}
${fig('phone-land', [['dots', 'Seiten: wischen oder tippen', 'r', 40], ['fs', 'Vollbild', 't', 60]])}
<ul>
<li><b>Nur Knöpfe:</b> Es gibt keine Menüs, keine Einstellungen und keine Layout-Wahl. Alles, was du dort siehst, hast du am PC gestaltet.</li>
<li><b>Reihenfolge:</b> Seite 1 ist <b>Zu Fuß</b>, Seite 2 <b>Im Schiff</b>, Seite 3 die <b>Energie</b>. Steigst du aus, springt das Handy zur Zu-Fuß-Seite, steigst du ein, zur Schiffsseite. Du kannst jederzeit selbst wischen.</li>
<li><b>Wischen:</b> Nach links oder rechts wischen wechselt die Seite. Die Punkte unten zeigen, wo du bist. Ein Knopf löst erst beim Loslassen aus, du kannst also auch auf einem Knopf ansetzen und wischen.</li>
<li><b>Vollbild:</b> Der Knopf unten rechts schaltet Vollbild ein und aus. Als App auf dem Startbildschirm (Kapitel 4) ist es ohnehin Vollbild.</li>
<li><b>Hochkant</b> wird das Raster in halber Auflösung von oben nach unten angeordnet.</li>
<li>Der Bildschirm bleibt an, und der Knopfdruck vibriert (wenn das Gerät es kann).</li>
</ul>
</section>

<section>
<h2><span class="n">8</span>Die Oberfläche gestalten</h2>
<p>Klicke auf die Karte <b>Oberfläche gestalten</b>. Es öffnet sich ein Fenster mit einem leeren 16:9-Raster, so wie ein quer gehaltenes Handy. Du baust die Oberfläche wie aus Bausteinen (Baukastenprinzip) und siehst sofort, wie sie am Handy aussieht. Gestaltet wird immer das aktive Layout.</p>
${fig('designer', [
  ['settings', 'Layout-Einstellungen', [330, 175]], ['presets', 'Eigene Presets', [400, 230]], ['pages', 'Seiten', [860, 175]], ['power', 'Energie nach der Schiffsseite', [790, 230]], ['grid', 'Rastergröße', 'b', 55],
  ['kit', 'Baukasten', 'r', 40],
  ['item', 'Verschieben', [430, 330]], ['handle', 'Größe', 'r', 60],
  ['icons', 'Symbol', 'l', 60], ['colors', 'Farblinie', 'l', 60], ['more', 'Taste & Aktion', 'l', 40], ['save', 'Speichern', 't', 40], ['foot', 'Seite gilt zu Fuß', 'r', 50],
])}
<ol class="steps">
<li><b>Baukasten (links):</b> Unter <b>Spielfunktionen</b> suchst du eine Aktion aus dem Spiel (englisch wie im Spiel, z. B. „landing“). Ist das Spiel verbunden, findest du hier auch Aktionen, die <b>ohne Taste</b> sind, etwa „Set scan mode“. Unter <b>Meine Knöpfe</b> liegen die Knöpfe, die schon im Layout sind, und <b>Leerer Knopf</b> legt einen neuen an. Zieh den Eintrag auf das Raster, oder tippe ihn an: Dann landet er an der ersten freien Stelle.</li>
<li><b>Zu Fuß oder im Schiff:</b> Hinter dem Seitennamen legt der Haken <b>Gilt zu Fuß</b> fest, dass eine Seite zu Fuß gezeigt wird. Solche Seiten stehen immer ganz vorn, danach folgen die Schiffsseiten, dann die Energie. Ohne eigene Zu-Fuß-Seite zeigt das Handy die Seiten des Layouts „Zu Fuß“.</li>
<li><b>Raster (Mitte):</b> Knopf anklicken wählt ihn, Ziehen verschiebt, die Ecke vergrößert, <kbd>Entf</kbd> löscht. Oben stellst du das Raster ein: <b>Grob</b> (12 Spalten), <b>Normal</b> (16) oder <b>Fein</b> (24). Beim Wechsel behalten alle Knöpfe ihre Größe; was nicht mehr passt, landet auf einer neuen Seite. Mit <b>＋</b> legst du weitere Seiten an.</li>
<li><b>Knopf bearbeiten (rechts):</b> Beschriftung, <b>Symbol</b> (56 mitgelieferte Linien-Symbole oder ein eigenes Emoji), <b>Farblinie oben</b> und Größe. Die Farbe ist nur die feine Linie am oberen Rand. Wählst du aus den Spielfunktionen, setzt Screen Citizen passend zur Aktion von selbst ein Symbol.</li>
<li><b>Speichern</b> übernimmt alles. Das Layout wird zum aktiven Layout, und die Geräte zeigen es sofort. <b>Verwerfen</b> macht alle Änderungen seit dem Öffnen rückgängig.</li>
</ol>
</section>

<section>
<h2><span class="n">9</span>Energieverteilung</h2>
<p>Die Energieverteilung deines Schiffs steht am Handy direkt hinter der Schiffsseite: Seite 1 ist Zu Fuß, Seite 2 Im Schiff, <b>Seite 3 die Energie</b>. Sie füllt die ganze Seite und zeigt alle Systeme des Schiffs mit ihren Segmenten: Waffen, Triebwerke, Schilde, jeden Kühler einzeln, Radar, Lebenserhaltung und weitere.</p>
${fig('phone-power', [['power', 'Alle Systeme auf einer Seite', [215, 392]], ['fs', 'Vollbild', 'l', 80]])}
<ul>
<li><b>+</b> und <b>−</b> senden die Tasten aus dem Spiel (Standard: <kbd>F5</kbd>–<kbd>F7</kbd>, mit <kbd>Alt</kbd> für weniger) und zählen in der Anzeige mit.</li>
<li>Gesamtzahl und Maximalwerte kommen automatisch für über 300 Schiffe. Grundlage ist das Standard-Fitting (Daten: Star Citizen Wiki). Das Panel passt sich dem <b>erkannten Schiff</b> an.</li>
<li>Hat das Spiel für ein System keine eigene Taste (zum Beispiel einzelne Kühler), zählt das Panel nur für dich mit, ohne eine Taste zu senden.</li>
<li><b>Wichtig:</b> Die Segmente meldet das Spiel nicht, sie sind geschätzt. Nur ob ein System Strom hat, ist bei verbundenem Spiel echt: Ohne Strom steht dort <b>AUS</b>. Weicht die Anzeige ab, tippe auf <b>Zurücksetzen</b>: Im Spiel und im Panel gilt dann wieder die Grundverteilung. Nach einem Tod passiert das von selbst.</li>
<li>Einrichten (Schiff wählen, Komponenten ändern, Modul entfernen oder hinzufügen) kannst du am PC in den Layout-Einstellungen (nächstes Kapitel).</li>
</ul>
</section>

<section>
<h2><span class="n">10</span>Layout-Einstellungen und eigene Presets</h2>
<p>Im Gestalter öffnet <b>Layout-Einstellungen</b> alles, was zum ganzen Layout gehört:</p>
${fig('layout-settings', [['name', 'Name; „zu Fuß“ = Layout zu Fuß', 'r', 60], ['colors', 'MFD-Farben und Ecken', 'r', 60], ['ships', 'Schiffe zuordnen', 'r', 60], ['power', 'Energie-Modul', [800, 560]]])}
<ul>
<li><b>MFD-Farben:</b> „Automatisch (nach Schiff)“, ein fester Hersteller oder „Eigene Farben“. Drake leuchtet orange, Aegis cyan, Anvil grün, Origin champagner, MISC türkis, Argo gelb und so weiter.</li>
<li><b>Layout für zu Fuß:</b> Der Haken „Layout für zu Fuß“ macht das Layout zum Lieferanten der Zu-Fuß-Seite für alle Layouts, die keine eigene haben (das mitgelieferte „Zu Fuß“).</li>
<li><b>Schiffe:</b> Bei diesen Schiffen wechselt das aktive Layout automatisch hierher. Die Beispiel-Layouts „Mining“ und „Bergung“ sind schon für Prospector, MOLE, Vulture und Reclaimer eingerichtet.</li>
<li><b>Betriebsart:</b> Das Layout kann beim Mining, Bergen oder Scannen von selbst erscheinen. Das braucht die Verbindung zum Spiel (Kapitel 6). Endet die Tätigkeit, kommt das vorige Layout zurück.</li>
<li><b>Energie:</b> Segmente, Tasten und Komponenten; mit „Automatisch an erkanntes Schiff anpassen“ übernimmt das Panel sofort die Werte des Schiffs.</li>
<li><b>Als neues Schiff kopieren</b> macht aus dem Layout eine Kopie für ein anderes Schiff, <b>Teilen</b> erzeugt einen Code (Kapitel 15), <b>Layout löschen</b> entfernt es.</li>
</ul>
</section>

<section>
<h3>Eigene Presets: sichern und wiederherstellen</h3>
<p>Ein Preset sichert den ganzen Stand eines Layouts unter einem Namen, zum Beispiel „Mein Mining-Aufbau“. Du kannst danach nach Herzenslust umbauen und jederzeit zurückspringen. Presets bleiben auf deinem PC gespeichert und kommen nicht in den Austausch mit anderen.</p>
${fig('presets', [['save', 'Aktuellen Stand sichern', 'r', 60], ['list', 'Deine gesicherten Stände', 'r', 60], ['restore', 'Wiederherstellen', 'b', 50], ['del', 'Löschen', 'b', 40]])}
<ol class="steps">
<li>Im Gestalter auf <b>Eigene Presets</b> klicken, einen Namen eingeben, <b>Sichern</b>.</li>
<li>Später dasselbe Fenster öffnen und beim Preset auf <b>Wiederherstellen</b> klicken. Der Stand im Gestalter wird ersetzt; erst <b>Speichern</b> übernimmt ihn. Es geht also nichts kaputt, wenn du es dir anders überlegst: einfach <b>Verwerfen</b>.</li>
<li>Bei den mitgelieferten Layouts gibt es zusätzlich <b>Auf Original zurücksetzen</b>.</li>
</ol>
</section>

<section>
<h2><span class="n">11</span>Schiffserkennung und Spielgeschehen</h2>
<p>Star Citizen schreibt laufend in seine Protokolldatei <code>Game.log</code>, zum Beispiel wenn du in ein Schiff steigst. Screen Citizen liest mit und zeigt das Schiff oben rechts.</p>
<ul>
<li>Ist einem Layout das Schiff zugeordnet, wird es automatisch das aktive Layout, am PC und auf allen Geräten. Hat das Schiff kein eigenes Layout, gilt wieder das Standard-Layout.</li>
<li>Steigst du <b>aus</b>, bleibt das Layout, und das Handy springt zur Seite <b>Zu Fuß</b>; steigst du <b>ein</b>, springt es zur Schiffsseite.</li>
<li>Das Energie-Modul übernimmt sofort die Werte des Schiffs.</li>
<li>Die Farben wechseln zu den MFD-Farben des Herstellers.</li>
<li>Das automatische Wechseln steuerst du am PC in den Einstellungen (Abschnitt „Layouts und Sprache“).</li>
</ul>
<div class="tip">Eigenes Layout für dein Schiff: Layout öffnen, im Gestalter <b>Layout-Einstellungen → „Als neues Schiff kopieren“</b>, dann unter <b>Schiffe</b> dein Schiff suchen und hinzufügen.</div>
<h3>Spielgeschehen</h3>
<p>In der Desktop-App zeigt <b>Spielgeschehen</b> live, was die <code>Game.log</code> verrät:</p>
${fig('info', [['ship', 'Schiff oder zu Fuß', 'b', 40], ['chips', 'Schutzzone, überwacht, Gebiet', 'b', 50], ['stats', 'Deine Runde in Zahlen', 'r', 40], ['events', 'Was zuletzt passiert ist', 'l', 30]])}
<p>Nach einem Tod oder wenn dein Schiff zerstört wurde, setzt das Panel die An/Aus-Anzeigen und die Energie zurück, denn im Spiel ist dann auch alles neu.</p>
</section>

<section>
<h2><span class="n">12</span>Knöpfe bearbeiten und Makros</h2>
<p>Wähle im Gestalter einen Knopf und klicke rechts auf <b>Taste &amp; Aktion ändern …</b>. Am einfachsten suchst du die <b>Aktion im Spiel</b> (z. B. „landing“): Taste, Drück-Art und Beschriftung werden dann automatisch gesetzt, und der Import hält die Taste aktuell.</p>
${fig('button-editor', [['action', 'Gewählte Spielaktion', 'r', 60], ['search', 'Aktion suchen', 'r', 60], ['key', 'Taste (falls ohne Aktion)', 'r', 60], ['mode', 'Kurz, halten oder lang', 'r', 60]])}
<h3>Knopf-Arten</h3>
<table>
<tr><th>Knopf-Art</th><th>So funktioniert er</th></tr>
<tr><td>Kurz drücken</td><td>Tippen sendet einen kurzen Tastendruck.</td></tr>
<tr><td>Halten</td><td>Die Taste bleibt gedrückt, solange dein Finger auf dem Knopf liegt (z. B. Freie Sicht).</td></tr>
<tr><td>Lang drücken</td><td>Ein Tipp hält die Taste für eine feste Zeit (z. B. Autoland, NAV/SCM). Angezeigt als „lang“.</td></tr>
<tr><td>An/Aus</td><td>Der Knopf leuchtet, wenn etwas an ist. Mit verbundenem Spiel ist das der echte Zustand, sonst zeigt er, was du getippt hast; nach einem Tod setzt sich die Anzeige von selbst zurück.</td></tr>
</table>
<p>Tasten schreibst du so: <kbd>N</kbd>, <kbd>F5</kbd>, <kbd>LAlt+N</kbd>, <kbd>RCtrl+Num5</kbd>. Die komplette Liste steht in <code>docs/layouts.md</code>.</p>
</section>

<section>
<h3>Makros: mehrere Schritte mit einem Tipp</h3>
<p>Unter <b>„Danach weitere Tasten (Makro)“</b> hängst du weitere Schritte an. Jeder Schritt hat eine Aktion oder Taste und eine Pause davor. Beispiel im Standard-Layout: <b>Startklar + Freigabe</b> löst Flight Ready aus und 3 Sekunden später Landeerlaubnis. Mit verbundenem Spiel geht jeder Schritt direkt ans Spiel, wenn es ihn anbietet. Lehnt es einen Schritt ab, endet das Makro dort, und das Handy sagt es dir.</p>
${fig('macro', [['steps', 'Weitere Schritte', 'r', 60], ['wait', 'Pause vor dem Schritt', 'b', 40], ['add', 'Noch eine Taste', 'r', 60]])}
</section>

<section>
<h2><span class="n">13</span>Zusatzfunktionen am PC</h2>
<p>Unter den Editoren findest du Werkzeuge, die den Spielalltag leichter machen. Sie laufen nur in der Desktop-App; das Handy bleibt frei für deine Knöpfe. Die Preise kommen von <b>UEX</b> (uexcorp.space), einer kostenlosen Datenbank, in die Spieler Preise eintragen. Sie werden alle 15 Minuten aufgefrischt.</p>
<h3>Handelsrouten</h3>
${fig('trade', [['form', 'Laderaum und Budget', 'b', 50], ['route', 'Wo kaufen, wo verkaufen', 'b', 70], ['profit', 'Gewinn für deine Ladung', 'b', 50]])}
<p><b>Handelsrouten</b> rechnet die besten Routen für deinen Laderaum aus. Ist dein Schiff erkannt, steht die Frachtgröße schon drin. Mit <b>System</b> grenzt du auf Stanton, Pyro oder Nyx ein.</p>
</section>

<section>
${fig('mining', [['ore', 'Erz wählen', 'b', 50], ['value', 'Wert deiner Ladung', 'b', 50], ['refineries', 'Raffinerie mit Bonus', 'b', 40], ['sells', 'Beste Verkaufsorte', 'b', 80]])}
<p><b>Erz und Raffinerie:</b> Tippe auf ein Erz. Du siehst, was deine Ladung wert ist, welche Raffinerie den besten Bonus gibt und wo du das Material am teuersten verkaufst.</p>
${fig('loadout', [['stats', 'Werte des Schiffs', 'b', 30], ['parts', 'Serienausstattung', 't', 30]])}
<p><b>Schiff</b> zeigt Kraftwerk, Schilde, Kühler, Quantumantrieb, Waffen und Werte des erkannten Schiffs (Serienausstattung, Daten: Star Citizen Wiki).</p>
</section>

<section>
${fig('tools', [['presets', 'Timer mit einem Tipp', 'r', 40], ['custom', 'Eigene Dauer: 15, 1:30, 2h', 'b', 40], ['running', 'Läuft – mit Ton', 'b', 30]])}
<p><b>Timer, Notizen und Checkliste:</b> Timer laufen weiter, auch wenn du den Reiter wechselst. Die Checkliste hakst du vor dem Start ab, Notizen bleiben gespeichert. Zusammen mit dem Spielgeschehen (Kapitel 11) sind das alles Hilfen für den Moment, in dem du am PC sitzt, ohne dass sie Platz auf dem Handy brauchen.</p>
</section>

<section>
<h2><span class="n">14</span>Einstellungen</h2>
<p>Das Zahnrad oben rechts öffnet die Einstellungen der Desktop-App. Sie sind bewusst kurz: Anzeige und Bedienung am Handy gibt es nicht mehr einzustellen, weil dort alles aus deinem Layout kommt.</p>
${fig('settings', [['folder', 'Spielordner prüfen oder ändern', 'r', 40], ['layouts', 'Automatisch wechseln, Sprache', 'r', 40], ['overlay', 'Stream-Overlay (OBS)', 'r', 40]])}
<ul>
<li><b>Spielordner:</b> Steht dort „Gefunden“, ist alles gut. Sonst gib den Ordner deines Spiels an.</li>
<li><b>Layouts und Sprache:</b> „Layout automatisch nach Schiff wechseln“ und die Sprache der Oberfläche.</li>
<li><b>Stream-Overlay (OBS):</b> Kopiere die Adresse und füge in OBS eine <b>Browserquelle</b> mit dieser Adresse hinzu. Sie zeigt das Spielgeschehen mit durchsichtigem Hintergrund. Am besten Breite 420 und Höhe 600. Diese Adresse kann nur zuschauen, keine Tasten drücken. Trotzdem nicht im Stream zeigen; mit <b>Neue Adresse</b> wird die alte ungültig.</li>
</ul>
</section>

<section>
<h2><span class="n">15</span>Layouts hinzufügen und teilen</h2>
<p>Klicke auf die Karte <b>Layout hinzufügen</b> (oder in der Layout-Auswahl ganz unten auf <b>„＋ Layout hinzufügen …“</b>). Dort findest du fertige Vorlagen, ein leeres Layout und das Feld für einen Code von Freunden.</p>
${fig('library', [['cards', 'Vorlage antippen = hinzufügen', 'b', 30], ['code', 'Code von Freunden einfügen', 't', 30]])}
<p>Dein eigenes Layout teilst du im Gestalter unter <b>Layout-Einstellungen → Teilen</b>: Du bekommst einen Code (beginnt mit <code>SC1:</code>), den du z. B. per Discord schickst, oder eine Datei. Der Code enthält nur das Layout, keine Zugangsschlüssel.</p>
</section>

<section>
<h2><span class="n">16</span>Sicherheit und Datenschutz</h2>
<ul>
<li><b>Verschlüsselt:</b> Tablet und PC sprechen nur über TLS 1.3 miteinander, mit einem eigenen Zertifikat pro Installation und modernem Schlüsselaustausch. Das Zertifikat stammt von einer kleinen Zertifizierungsstelle auf deinem PC, die nur für Adressen im Heimnetz gilt.</li>
<li><b>Zugangsschlüssel:</b> 128 Bit, steckt im QR-Code. Nach 10 falschen Versuchen pro Minute wird gesperrt.</li>
<li><b>Nur dein Netzwerk:</b> Zugriffe aus dem Internet werden abgewiesen, auch wenn ein Port versehentlich freigegeben ist.</li>
<li><b>Nur Knöpfe aus dem Layout:</b> Ein Gerät kann keine beliebigen Tasten senden. Verändern kann man Layouts nur an der Desktop-App.</li>
<li><b>Kein Konto, keine Nutzungsdaten.</b> Es werden keine persönlichen Daten erhoben. Ins Internet gehen nur die Werkzeuge Handel und Mining, um öffentliche Preise von UEX zu laden.</li>
</ul>
<h2 style="margin-top:22px"><span class="n">17</span>Hilfe bei Problemen</h2>
<table>
<tr><th>Problem</th><th>Lösung</th></tr>
<tr><td>Tablet findet das Panel nicht</td><td>Selbes WLAN? Firewall-Abfrage für <b>Private Netzwerke</b> erlaubt? Gast-WLANs trennen Geräte oft voneinander.</td></tr>
<tr><td>„Zugangsschlüssel falsch“</td><td>Der Schlüssel wurde erneuert. QR-Code neu scannen (Karte <b>Gerät verbinden</b>).</td></tr>
<tr><td>Am Handy fehlt etwas oder sieht anders aus</td><td>Am PC gestalten und <b>Speichern</b>: Das Handy folgt sofort. Prüfe oben links, dass das richtige Layout aktiv ist.</td></tr>
<tr><td>Knopf drückt die falsche Taste</td><td>Tasten importieren (Karte <b>Tastenbelegung importieren</b>). Ohne Spielaktion: Taste im Gestalter prüfen.</td></tr>
<tr><td>Spiel reagiert nicht</td><td>Star Citizen muss das aktive Fenster sein. Läuft das Spiel als Administrator, Screen Citizen ebenfalls als Administrator starten.</td></tr>
<tr><td>„Mit dem Spiel verbinden“ findet nichts</td><td>Läuft das Spiel, und steht <b>Game Telemetry</b> auf „Yes“? Wurde die Passphrase im Spiel erneuert, neu kopieren und einfügen.</td></tr>
<tr><td>„Geht im Spiel gerade nicht“</td><td>Das Spiel lehnt die Aktion ab, zum Beispiel weil ein Menü offen ist oder du nicht am richtigen Platz sitzt.</td></tr>
<tr><td>Energie-Anzeige stimmt nicht</td><td><b>Zurücksetzen</b> tippen. Die Segmente meldet das Spiel nicht.</td></tr>
<tr><td>Ich habe etwas verbaut</td><td>Eigene Presets: Gestalter → <b>Eigene Presets</b> → <b>Wiederherstellen</b>. Mitgelieferte Layouts: <b>Auf Original zurücksetzen</b>.</td></tr>
<tr><td>Schiff wird nicht erkannt</td><td>Einstellungen öffnen: Steht beim Spielordner „Gefunden“? Wenn nicht, den Ordner deines Spiels eintragen. Die Erkennung kann sich mit Spiel-Updates ändern.</td></tr>
<tr><td>Handel/Mining zeigt nichts</td><td>Der PC braucht Internet. Mit <b>Aktualisieren</b> neu laden.</td></tr>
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
<li>Import key bindings</li><li>Connect to the game</li><li>How it works: design on the PC, play on the phone</li><li>Design the interface</li><li>Power distribution</li>
<li>Layout settings and your own presets</li><li>Ship detection and game activity</li><li>Editing buttons and macros</li><li>Extra tools on the PC</li>
<li>Settings</li><li>Add and share layouts</li><li>Security and privacy</li><li>Troubleshooting</li>
</ol>
<h2><span class="n">1</span>What is Screen Citizen?</h2>
<p class="lead">Screen Citizen turns a tablet, a phone or a second touch monitor into a control panel for Star Citizen. You tap a button, and it happens on your gaming PC: directly in the game or through the matching key.</p>
<ul>
<li>Buttons for landing gear, Flight Ready, lights, shields, countermeasures and much more</li>
<li>Power distribution with all systems and values of your ship, as a page of its own on the phone</li>
<li>Imports your key bindings from the game in one click</li>
<li>Officially connected to the game if you like: buttons show the real state, plus live displays for shields, fuel, warnings and more</li>
<li>Detects whether you are in a ship or on foot and jumps to the matching page on the phone by itself; ships with a layout of their own also switch the layout</li>
<li>You design <b>only on the PC</b>: a free grid you build with drag and drop. Phone and tablet show it exactly like that</li>
<li>Own presets: save your state and restore it any time</li>
<li>Also on the PC: trade routes, ore prices and refineries (UEX), your ship's loadout, game activity, timers, checklist, notes and an overlay for your stream</li>
<li>Free, open source (GPL-3.0), encrypted, no account</li>
</ul>
<div class="tip"><b>Fair play:</b> Screen Citizen presses keys like your keyboard and, if you like, uses the game's official interface. You start every action yourself with a button. It does not read game memory and does not change game files. Without that connection it only reads two text files the game writes itself: <code>Game.log</code> (for ship detection) and <code>actionmaps.xml</code> (your key bindings).</div>
<p><b>You need:</b> Windows 10 or 11 with Star Citizen and a tablet or phone on the same Wi-Fi (or a touch monitor on your PC).</p>
</section>

<section>
<h2><span class="n">2</span>Installation</h2>
<ol class="steps">
<li>Download the installer <code>Screen-Citizen_…_x64-setup.exe</code> from the project's GitHub page ("Releases").</li>
<li>Run the installer. Windows may say "Windows protected your PC" because the file has no paid signature. Click <b>More info</b>, then <b>Run anyway</b>.</li>
<li>Start <b>Screen Citizen</b>. Windows Firewall asks whether the app may use the network. Allow <b>private networks</b> only.</li>
<li>The desktop app window opens. This is where you design everything; you play on the phone or tablet.</li>
</ol>
<div class="tip">A touch monitor on the PC works just like a tablet: open the address shown in the "Connect device" dialog in its browser.</div>
<h2 style="margin-top:22px"><span class="n">3</span>First steps</h2>
<p>On first start a short assistant welcomes you. It first looks for Star Citizen by itself, on all drives. A green tick means: found. If nothing is found, tap <b>Set game folder</b> and enter the folder your game is in (e.g. <code>D:\\Games\\StarCitizen</code>). Open the assistant again any time with the question mark.</p>
${fig('welcome', [['steps', 'Five steps to start', 'l', 40], ['lang', 'Choose language', 'b', 60], ['go', 'Close assistant', 'b', 50]])}
</section>

<section>
<h2><span class="n">4</span>Connect a tablet or phone</h2>
<ol class="steps">
<li>In the desktop app, click the <b>Connect device</b> card.</li>
<li>Scan the QR code with your tablet's or phone's camera. Both devices must be on the same Wi-Fi.</li>
<li>The browser warns the first time ("connection is not private"). That is expected here because your PC created the certificate itself. Choose <b>Advanced → Proceed</b>.</li>
<li>You get rid of the warning once per phone: in the same dialog, <b>"Remove the security warning for good"</b> unfolds the steps for Android and iPhone. You download your PC's certificate (a QR code of its own leads there) and install it. It only applies to addresses in your home network.</li>
<li>Then choose <b>"Add to Home Screen"</b> in the browser menu. The panel starts like an app in full screen. The button at the bottom right also switches to full screen without the app.</li>
</ol>
${fig('connect', [['qr', 'Scan with your camera', 'r', 80], ['fp', 'Fingerprint to check', 'r', 30], ['cert', 'Remove the warning for good', 'l', 40]])}
<div class="warn">Anyone who sees the QR code can use the panel. Do not show it on stream. If it was visible: click <b>Generate new access key</b> at the bottom of the "Connect device" dialog, and the old code stops working.</div>
</section>

<section>
<h2><span class="n">5</span>Import key bindings</h2>
<p>Buttons know their game action (for example "Landing gear"). One click is enough and every button gets the key you set in Star Citizen.</p>
<ol class="steps">
<li>Click the <b>Import key bindings</b> card.</li>
<li>Click <b>Import now</b>. Screen Citizen finds your <code>actionmaps.xml</code> in the game folder by itself.</li>
<li>Done. The list shows how many keys were updated in which layout.</li>
</ol>
${fig('keys', [['btn', 'One click is enough', 'r', 40], ['result', 'What was updated', 'r', 40], ['other', 'Game installed elsewhere?', 'b', 50]])}
<div class="tip">Changed keys in the game? Just import again. If the game is not in the usual folder, use <b>"Use another file"</b> and pick <code>StarCitizen\\LIVE\\user\\client\\0\\Profiles\\default\\actionmaps.xml</code>.</div>
</section>

<section>
<h2><span class="n">6</span>Connect to the game</h2>
<p class="lead">Star Citizen can officially tell programs on your PC what is going on in the game. This is optional and set up once. Without the connection everything keeps working through keys.</p>
<ol class="steps">
<li>In the game: Options → <b>Comms, FOIP, VR &amp; Head Tracking</b>, scroll to the end. Set <b>Game Telemetry</b> to "Yes".</li>
<li>Leave <b>Local Services Access</b> on "Local Only".</li>
<li>Set <b>Game Telemetry Actions</b> to "Yes", so that buttons act directly in the game.</li>
<li>Click <b>Game Telemetry Passphrase</b> (this copies it). In Screen Citizen click the <b>Connect to the game</b> card, paste it, <b>Connect</b>.</li>
</ol>
${fig('sdk', [['state', 'Connected: ship and switches', 'r', 20], ['form', 'Paste the passphrase', 'r', 20]])}
<ul>
<li><b>Real state:</b> buttons for landing gear, lights, power, shields and flight assists light up the way it really is in the game. The phone then shows <b>LIVE</b> at the bottom left.</li>
<li><b>Direct buttons:</b> what the game accepts directly works even while another window is in front. Everything else still uses the key.</li>
<li><b>Matching layout:</b> while mining, salvaging or scanning the layout can switch by itself and back again (chapter 10).</li>
</ul>
<div class="tip">The passphrase stays on your PC. Only this PC and your connected devices see game data; it never goes to the internet or into the stream overlay. <b>Disconnect</b> deletes the passphrase.</div>
</section>

<section>
<h3>Live displays</h3>
<p>While the game is connected, the phone also shows values: shields, hull, fuel, quantum, warnings, contract, flight (speed, altitude, boost, NAV/SCM), defense (decoys and noise), vitals and location. You find them in the designer under <b>Displays</b> and drag them onto the grid. <b>Ready-made status page for the ship</b> adds a whole page at once. Displays never trigger anything.</p>
${fig('shows', [['whole', 'Add the ready-made page', 'r', 60], ['list', 'Or drag single ones', 'r', 60]])}
${fig('phone-status', [['live', 'Real data', 'r', 40]])}
</section>

<section>
<h2><span class="n">7</span>How it works: design on the PC, play on the phone</h2>
<p class="lead">There is exactly one place to change things: the desktop app on the PC. Phone and tablet only show the finished interface, plus a full-screen button. That way there are never two different versions.</p>
${fig('overview', [
  ['layout', 'Choose active layout', 'b', 50], ['ship', 'Detected ship', [860, 80]],
  ['settings', 'Settings', [1010, 135]], ['help', 'Help', [1200, 80]], ['dot', 'Connection', [1180, 190]],
  ['design', 'Design the interface', [212, 300]], ['library', 'Add layout', [426, 360]], ['keys', 'Import keys', [640, 300]], ['connect', 'Connect device', [854, 360]], ['sdk', 'Connect to the game', [1068, 300]],
  ['tabs', 'Extra tools', [640, 430]],
])}
<ul>
<li><b>Active layout:</b> The layout at the top left applies to <b>all</b> devices. Switch it on the PC and the phone and tablet switch right away. Saving a layout makes it the active one.</li>
<li><b>Editors (top):</b> design the interface, add layouts, import key bindings, connect a device, connect to the game.</li>
<li><b>Extra tools (below):</b> trade routes, ore and refinery, ship data, game activity, timer, notes, checklist (chapter 13).</li>
<li>The dot at the top right shows the connection: green = connected, yellow = connecting, red = disconnected.</li>
</ul>
</section>

<section>
<h3>On phone and tablet</h3>
${fig('phone-foot', [['dots', 'On foot · In the ship · Power', 'r', 40]])}
${fig('phone-land', [['dots', 'Pages: swipe or tap', 'r', 40], ['fs', 'Full screen', 't', 60]])}
<ul>
<li><b>Buttons only:</b> there are no menus, no settings and no layout choice. Everything you see there, you designed on the PC.</li>
<li><b>Order:</b> page 1 is <b>On foot</b>, page 2 <b>In the ship</b>, page 3 the <b>power</b>. When you leave the ship the phone jumps to the on-foot page, when you board it jumps to the ship page. You can swipe yourself any time.</li>
<li><b>Swipe:</b> swiping left or right changes the page. The dots at the bottom show where you are. A button fires when you lift your finger, so you can start on a button and swipe.</li>
<li><b>Full screen:</b> the button at the bottom right turns full screen on and off. As an app on the home screen (chapter 4) it is full screen anyway.</li>
<li><b>In portrait</b> the grid is shown at half resolution, laid out from top to bottom.</li>
<li>The screen stays on, and a press vibrates (if the device can).</li>
</ul>
</section>

<section>
<h2><span class="n">8</span>Design the interface</h2>
<p>Click the <b>Design the interface</b> card. A window opens with an empty 16:9 grid, like a phone held sideways. You build the interface like from building blocks and see right away how it looks on the phone. You always design the active layout.</p>
${fig('designer', [
  ['settings', 'Layout settings', [330, 175]], ['presets', 'My presets', [400, 230]], ['pages', 'Pages', [860, 175]], ['power', 'Power after the ship page', [790, 230]], ['grid', 'Grid size', 'b', 55],
  ['kit', 'Toolbox', 'r', 40],
  ['item', 'Move', [430, 330]], ['handle', 'Size', 'r', 60],
  ['icons', 'Icon', 'l', 60], ['colors', 'Colour line', 'l', 60], ['more', 'Key & action', 'l', 40], ['save', 'Save', 't', 40], ['foot', 'Page is for on foot', 'r', 50],
])}
<ol class="steps">
<li><b>Toolbox (left):</b> under <b>Game functions</b> you search an action from the game (e.g. "landing"). While the game is connected you also find actions with <b>no key</b> here, such as "Set scan mode". Under <b>My buttons</b> are the buttons already in the layout, and <b>Blank button</b> creates a new one. Drag the entry onto the grid, or tap it: it lands on the first free spot.</li>
<li><b>On foot or in the ship:</b> next to the page name, the <b>On foot</b> tick marks a page as shown on foot. Such pages always come first, then the ship pages, then the power. Without a page of your own the phone shows the pages of the "On foot" layout (marked "On foot · automatic" in the designer).</li>
<li><b>Grid (middle):</b> click a button to select it, drag to move, drag the corner to resize, <kbd>Del</kbd> deletes. At the top you set the grid: <b>Coarse</b> (12 columns), <b>Normal</b> (16) or <b>Fine</b> (24). When you switch, every button keeps its size; what no longer fits moves to a new page. <b>＋</b> adds more pages.</li>
<li><b>Edit button (right):</b> label, <b>icon</b> (56 built-in line icons or an emoji of your own), <b>colour line on top</b> and size. The colour is just the thin line along the top edge and is off by default. If you choose from the game functions, Screen Citizen picks a matching icon for the action by itself.</li>
<li><b>Save</b> applies everything. The layout becomes the active layout and the devices show it right away. <b>Discard</b> undoes all changes since you opened the window.</li>
</ol>
</section>

<section>
<h2><span class="n">9</span>Power distribution</h2>
<p>On the phone, your ship's power distribution comes right after the ship page: page 1 is on foot, page 2 in the ship, <b>page 3 the power</b>. It fills the whole page and shows all of the ship's systems with their segments: weapons, thrusters, shields, every cooler on its own, radar, life support and more.</p>
${fig('phone-power', [['power', 'All systems on one page', [200, 392]], ['fs', 'Full screen', 'l', 80]])}
<ul>
<li><b>+</b> and <b>−</b> send the game's keys (default: <kbd>F5</kbd>–<kbd>F7</kbd>, with <kbd>Alt</kbd> for less) and count along in the display.</li>
<li>Totals and maximum values come automatically for more than 300 ships, based on the stock loadout (data: Star Citizen Wiki). The panel adapts to the <b>detected ship</b>.</li>
<li>If the game has no key of its own for a system (for example single coolers), the panel just counts for you without sending a key.</li>
<li><b>Important:</b> the game does not report the segments, they are estimated. Only whether a system has power is real while the game is connected: without power it says <b>OFF</b>. If the display drifts, tap <b>Reset</b>: game and panel are back to the base distribution. After a death this happens by itself.</li>
<li>You set it up (choose the ship, change components, remove or add the module) on the PC in the layout settings (next chapter).</li>
</ul>
</section>

<section>
<h2><span class="n">10</span>Layout settings and your own presets</h2>
<p>In the designer, <b>Layout settings</b> opens everything that belongs to the whole layout:</p>
${fig('layout-settings', [['name', 'Name; "on foot" = on-foot layout', 'r', 60], ['colors', 'MFD colours and corners', 'r', 60], ['ships', 'Assign ships', 'r', 60], ['power', 'Power module', [800, 560]]])}
<ul>
<li><b>MFD colours:</b> "Automatic (by ship)", a fixed manufacturer or "Custom colours". Drake glows orange, Aegis cyan, Anvil green, Origin champagne, MISC teal, Argo yellow and so on.</li>
<li><b>On-foot layout:</b> the "On-foot layout" tick makes a layout the supplier of the on-foot page for all layouts that have none of their own (the bundled "On foot").</li>
<li><b>Ships:</b> for these ships the active layout switches here automatically. The example layouts "Mining" and "Salvage" are already set up for Prospector, MOLE, Vulture and Reclaimer.</li>
<li><b>Activity:</b> the layout can appear by itself while mining, salvaging or scanning. This needs the connection to the game (chapter 6). When the activity ends, the previous layout comes back.</li>
<li><b>Power:</b> segments, keys and components; with "Adjust automatically to the detected ship" the panel takes the ship's values right away.</li>
<li><b>Copy as new ship</b> makes a copy of the layout for another ship, <b>Share</b> creates a code (chapter 15), <b>Delete layout</b> removes it.</li>
</ul>
</section>

<section>
<h3>Your own presets: save and restore</h3>
<p>A preset saves the whole state of a layout under a name, for example "My mining setup". Then you can rebuild as much as you like and jump back any time. Presets stay on your PC and are not shared with anyone.</p>
${fig('presets', [['save', 'Save the current state', 'r', 60], ['list', 'Your saved states', 'r', 60], ['restore', 'Restore', 'b', 50], ['del', 'Delete', 'b', 40]])}
<ol class="steps">
<li>In the designer click <b>My presets</b>, type a name, <b>Save</b>.</li>
<li>Later open the same window and click <b>Restore</b> next to the preset. The state in the designer is replaced; only <b>Save</b> keeps it. So nothing breaks if you change your mind: just <b>Discard</b>.</li>
<li>For the bundled layouts there is also <b>Reset to original</b>.</li>
</ol>
</section>

<section>
<h2><span class="n">11</span>Ship detection and game activity</h2>
<p>Star Citizen keeps writing into its log file <code>Game.log</code>, for example when you board a ship. Screen Citizen reads along and shows the ship at the top right.</p>
<ul>
<li>If a layout is assigned to that ship, it becomes the active layout automatically, on the PC and on all devices. If the ship has no layout of its own, the default layout applies again.</li>
<li>When you <b>leave</b> the ship the layout stays and the phone jumps to the <b>On foot</b> page; when you <b>board</b> it jumps to the ship page.</li>
<li>The power module takes the ship's values right away.</li>
<li>The colours switch to the manufacturer's MFD colours.</li>
<li>You control automatic switching on the PC in the settings (section "Layouts and language").</li>
</ul>
<div class="tip">Own layout for your ship: open a layout, in the designer choose <b>Layout settings → "Copy as new ship"</b>, then search and add your ship under <b>Ships</b>.</div>
<h3>Game activity</h3>
<p>In the desktop app, <b>Game activity</b> shows live what <code>Game.log</code> tells:</p>
${fig('info', [['ship', 'Ship or on foot', 'b', 40], ['chips', 'Armistice, monitored, area', 'b', 50], ['stats', 'Your session in numbers', 'r', 40], ['events', 'What happened last', 'l', 30]])}
<p>After a death or when your ship was destroyed, the panel resets the on/off displays and the power, because everything is fresh in the game too.</p>
</section>

<section>
<h2><span class="n">12</span>Editing buttons and macros</h2>
<p>Select a button in the designer and click <b>Change key &amp; action …</b> on the right. The easiest way is to search the <b>game action</b> (e.g. "landing"): key, press type and label are set automatically, and the import keeps the key up to date.</p>
${fig('button-editor', [['action', 'Chosen game action', 'r', 60], ['search', 'Search action', 'r', 60], ['key', 'Key (without action)', 'r', 60], ['mode', 'Tap, hold or long', 'r', 60]])}
<h3>Button types</h3>
<table>
<tr><th>Button type</th><th>How it works</th></tr>
<tr><td>Tap</td><td>A tap sends a short key press.</td></tr>
<tr><td>Hold</td><td>The key stays pressed while your finger is on the button (e.g. free look).</td></tr>
<tr><td>Long press</td><td>One tap holds the key for a fixed time (e.g. autoland, NAV/SCM). Shown as "long".</td></tr>
<tr><td>On/off</td><td>The button lights up while something is on. With the game connected this is the real state, otherwise it shows what you tapped; after a death the display resets by itself.</td></tr>
</table>
<p>Write keys like this: <kbd>N</kbd>, <kbd>F5</kbd>, <kbd>LAlt+N</kbd>, <kbd>RCtrl+Num5</kbd>. The full list is in <code>docs/layouts.md</code>.</p>
</section>

<section>
<h3>Macros: several steps with one tap</h3>
<p>Under <b>"Then press more keys (macro)"</b> you add more steps. Each step has an action or key and a pause before it. Example in the default layout: <b>Ready + clearance</b> runs Flight Ready and requests landing 3 seconds later. With the game connected, each step goes straight to the game if it offers it. If it refuses a step, the macro stops there and the phone tells you.</p>
${fig('macro', [['steps', 'More steps', 'r', 60], ['wait', 'Pause before the step', 'b', 40], ['add', 'One more key', 'r', 60]])}
</section>

<section>
<h2><span class="n">13</span>Extra tools on the PC</h2>
<p>Below the editors you find tools that make everyday play easier. They only run in the desktop app, so the phone stays free for your buttons. Prices come from <b>UEX</b> (uexcorp.space), a free database where players report prices. They are refreshed every 15 minutes.</p>
<h3>Trade routes</h3>
${fig('trade', [['form', 'Cargo and budget', 'b', 50], ['route', 'Where to buy, where to sell', 'b', 70], ['profit', 'Profit for your load', 'b', 50]])}
<p><b>Trade routes</b> works out the best routes for your cargo hold. If your ship is detected, its cargo size is already filled in. <b>System</b> narrows it to Stanton, Pyro or Nyx.</p>
</section>

<section>
${fig('mining', [['ore', 'Choose ore', 'b', 50], ['value', 'Value of your load', 'b', 50], ['refineries', 'Refinery with bonus', 'b', 40], ['sells', 'Best places to sell', 'b', 80]])}
<p><b>Ore and refinery:</b> tap an ore. You see what your load is worth, which refinery gives the best bonus and where the material sells for most.</p>
${fig('loadout', [['stats', 'Ship stats', 'b', 30], ['parts', 'Stock components', 't', 30]])}
<p><b>Ship</b> shows power plant, shields, coolers, quantum drive, weapons and stats of the detected ship (stock loadout, data: Star Citizen Wiki).</p>
</section>

<section>
${fig('tools', [['presets', 'Timer with one tap', 'r', 40], ['custom', 'Own duration: 15, 1:30, 2h', 'b', 40], ['running', 'Running – with sound', 'b', 30]])}
<p><b>Timer, notes and checklist:</b> timers keep running when you switch tabs. You tick off the checklist before take-off, notes are kept. Together with game activity (chapter 11) these are helpers for when you are at the PC, without taking up room on the phone.</p>
</section>

<section>
<h2><span class="n">14</span>Settings</h2>
<p>The gear at the top right opens the desktop app's settings. They are short on purpose: there is nothing left to set for display and controls on the phone, because everything there comes from your layout.</p>
${fig('settings', [['folder', 'Check or change game folder', 'r', 40], ['layouts', 'Switch automatically, language', 'r', 40], ['overlay', 'Stream overlay (OBS)', 'r', 40]])}
<ul>
<li><b>Game folder:</b> if it says "Found", all is well. Otherwise enter your game's folder.</li>
<li><b>Layouts and language:</b> "Switch layout automatically by ship" and the interface language.</li>
<li><b>Stream overlay (OBS):</b> copy the address and add a <b>Browser source</b> with it in OBS. It shows game activity with a transparent background. Width 420 and height 600 work well. This address can only watch, never press keys. Still, do not show it on stream; <b>New address</b> makes the old one invalid.</li>
</ul>
</section>

<section>
<h2><span class="n">15</span>Add and share layouts</h2>
<p>Click the <b>Add layout</b> card (or <b>"＋ Add layout …"</b> at the bottom of the layout list). There you find ready-made templates, an empty layout and a field for a code from friends.</p>
${fig('library', [['cards', 'Tap a template = add it', 'b', 30], ['code', 'Paste a code from friends', 't', 30]])}
<p>Share your own layout in the designer under <b>Layout settings → Share</b>: you get a code (starting with <code>SC1:</code>) to send e.g. on Discord, or a file. The code contains only the layout, no access keys.</p>
</section>

<section>
<h2><span class="n">16</span>Security and privacy</h2>
<ul>
<li><b>Encrypted:</b> tablet and PC only talk over TLS 1.3, with a certificate per installation and modern key exchange. The certificate comes from a small certificate authority on your PC that only applies to addresses in your home network.</li>
<li><b>Access key:</b> 128 bits, contained in the QR code. After 10 wrong attempts per minute access is blocked.</li>
<li><b>Your network only:</b> requests from the internet are refused, even if a port was opened by mistake.</li>
<li><b>Only buttons from the layout:</b> a device cannot send arbitrary keys. Layouts can only be changed in the desktop app.</li>
<li><b>No account, no usage tracking.</b> No personal data is collected. Only the trading and mining tools go online, to load public prices from UEX.</li>
</ul>
<h2 style="margin-top:22px"><span class="n">17</span>Troubleshooting</h2>
<table>
<tr><th>Problem</th><th>Solution</th></tr>
<tr><td>Tablet cannot reach the panel</td><td>Same Wi-Fi? Firewall prompt for <b>private networks</b> allowed? Guest networks often isolate devices.</td></tr>
<tr><td>"Access key wrong"</td><td>The key was renewed. Scan the QR code again (<b>Connect device</b> card).</td></tr>
<tr><td>Something is missing or looks different on the phone</td><td>Design on the PC and <b>Save</b>: the phone follows right away. Check that the right layout is active at the top left.</td></tr>
<tr><td>Button presses the wrong key</td><td>Import keys (<b>Import key bindings</b> card). Without a game action: check the key in the designer.</td></tr>
<tr><td>Game does not react</td><td>Star Citizen must be the active window. If the game runs as administrator, run Screen Citizen as administrator too.</td></tr>
<tr><td>"Connect to the game" finds nothing</td><td>Is the game running and <b>Game Telemetry</b> set to "Yes"? If the passphrase was renewed in the game, copy and paste it again.</td></tr>
<tr><td>"Not possible in the game right now"</td><td>The game refuses the action, for example because a menu is open or you are not in the right seat.</td></tr>
<tr><td>Power display is wrong</td><td>Tap <b>Reset</b>. The game does not report the segments.</td></tr>
<tr><td>I messed something up</td><td>Own presets: designer → <b>My presets</b> → <b>Restore</b>. Bundled layouts: <b>Reset to original</b>.</td></tr>
<tr><td>Ship is not detected</td><td>Open the settings: does the game folder say "Found"? If not, enter your game's folder. Detection may change with game updates.</td></tr>
<tr><td>Trade/mining shows nothing</td><td>The PC needs internet. Tap <b>Refresh</b>.</td></tr>
</table>
<p style="margin-top:20px;font-size:9pt;color:#6a8090">Screen Citizen is free software (GPL-3.0). Ship data: Star Citizen Wiki (api.star-citizen.wiki). Prices: UEX (uexcorp.space). ${disclaimerEn}</p>
</section>`,
  },
};
