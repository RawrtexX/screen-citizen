# Store-Eintrag (zum Kopieren ins Partner Center)

## Deutsch

**Name:** Screen Citizen

**Kurzbeschreibung:**
Touch-Bedienfeld für Star Citizen auf Tablet, Handy oder zweitem Bildschirm. Kostenlos, ohne Konto.

**Beschreibung:**
Screen Citizen macht dein Tablet, Handy oder einen Touch-Monitor zum Cockpit-Bedienfeld für Star Citizen.

• Große Knöpfe für Fahrwerk, Landeerlaubnis, Quantum, Schilde und mehr – frei anordnen und beschriften
• Energieverteilung mit +/− wie im Schiff, Werte passend zu über 300 Schiffen
• Erkennt automatisch, in welchem Schiff du sitzt, und wechselt das Layout
• Makros: mehrere Tasten mit einem Tipp
• Werkzeuge: Timer, Checkliste, Notizen, Handelsrouten und Mining-Preise (UEX)
• Eigene Handy-Ansicht mit frei verschiebbaren Knöpfen
• Tastenbelegung mit einem Klick aus dem Spiel übernehmen
• Verbindung nur im eigenen WLAN, verschlüsselt (TLS 1.3), ohne Cloud und ohne Konto

Screen Citizen ist ein inoffizielles Fan-Projekt und steht in keiner Verbindung zu Cloud Imperium Games. Star Citizen® ist eine Marke von Cloud Imperium Rights LLC.

**Stichwörter:** Star Citizen, Stream Deck, Touch Panel, Button Box, MFD, Tablet, Cockpit

## English

**Short description:**
Touch control panel for Star Citizen on a tablet, phone or second screen. Free, no account.

**Description:**
Screen Citizen turns your tablet, phone or touch monitor into a cockpit control panel for Star Citizen.

• Big buttons for landing gear, landing requests, quantum, shields and more – arrange and label freely
• Power distribution with +/− like in the ship, values for over 300 ships
• Detects which ship you are sitting in and switches the layout automatically
• Macros: several keys with one tap
• Tools: timers, checklist, notes, trade routes and mining prices (UEX)
• Separate phone view with freely movable buttons
• Import your key bindings from the game in one click
• Connects only inside your own Wi-Fi, encrypted (TLS 1.3), no cloud, no account

Screen Citizen is an unofficial fan project and is not affiliated with Cloud Imperium Games. Star Citizen® is a trademark of Cloud Imperium Rights LLC.

## Begründung für `runFullTrust` (Partner Center fragt danach)

The app is a desktop companion for a PC game. It runs a small local web server so that tablets and phones in the user's own home network can act as a touch control panel, and it sends the chosen key presses to the game via the Windows SendInput API. It also reads the game's local log file to detect the current ship. These desktop features require full trust. The app collects no personal data and has no telemetry.
