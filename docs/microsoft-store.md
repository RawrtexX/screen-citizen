# Screen Citizen im Microsoft Store veröffentlichen (kostenlos)

Über den Store ist die App von Microsoft signiert: keine SmartScreen-Warnung mehr, Updates kommen
automatisch. Die Registrierung für Einzelentwickler kostet nichts. Das Repository darf privat
bleiben. Den Build (MSIX-Paket) erledigt GitHub Actions; nur die Schritte mit 👤 musst du selbst
machen, weil Microsoft deine Identität prüft.

## 1. 👤 Konto anlegen (einmalig, ca. 15 Minuten)

1. <https://storedeveloper.microsoft.com> öffnen → **Get started** → als **Einzelperson
   (Individual)** registrieren, mit deinem Microsoft-Konto.
2. Identität bestätigen (Ausweis + Selfie im Browser oder am Handy). Die Prüfung dauert meist
   Minuten bis wenige Tage.

## 2. 👤 Namen reservieren

1. Im [Partner Center](https://partner.microsoft.com/dashboard/apps-and-games/overview) →
   **Neues Produkt** → **MSIX- oder PWA-App**.
2. Name: `Screen Citizen` (falls vergeben: `Screen Citizen Panel`).
3. Links **Produktverwaltung → Produktidentität** öffnen. Dort stehen drei Werte:
   - `Package/Identity/Name`
   - `Package/Identity/Publisher` (beginnt mit `CN=`)
   - `Package/Properties/PublisherDisplayName`

## 3. Werte in GitHub eintragen

Schick mir die drei Werte, dann trage ich sie ein. Oder selbst: Repository → **Settings →
Secrets and variables → Actions → Variables** → **New repository variable**:

| Name | Wert |
|---|---|
| `MSIX_IDENTITY_NAME` | Package/Identity/Name |
| `MSIX_PUBLISHER` | Package/Identity/Publisher |
| `MSIX_PUBLISHER_NAME` | Package/Properties/PublisherDisplayName |

Danach unter **Actions → CI → Run workflow** bauen. Das Paket liegt als Artefakt
`screen-citizen-msix` (Datei `ScreenCitizen_0.1.N.0_x64.msix`) bereit.

## 4. 👤 Einreichung ausfüllen

Im Partner Center → **Einreichung starten**:

- **Preise und Verfügbarkeit**: Kostenlos, alle Märkte.
- **Eigenschaften**: Kategorie *Dienstprogramme & Tools* (oder *Spiele → Begleit-App*).
  Datenschutzrichtlinie: Link zu `PRIVACY.md` (muss öffentlich erreichbar sein, siehe unten).
- **Altersfreigaben**: Fragebogen ausfüllen (keine Gewalt, kein Chat, keine Käufe → USK 0 / PEGI 3).
- **Pakete**: die `.msix`-Datei hochladen.
- **Store-Einträge**: Texte aus [`packaging/msix/store-listing.md`](../packaging/msix/store-listing.md)
  kopieren, Screenshots aus `docs/`/Projektdateien hochladen (mind. 1, 1366×768 oder größer).
- **Eingeschränkte Funktion `runFullTrust`**: Begründung aus `store-listing.md` einfügen.
- **Einreichen**. Die Prüfung dauert meist 1–3 Tage.

### Datenschutzrichtlinie öffentlich machen

Der Store verlangt eine öffentlich erreichbare Adresse. Solange das Repo privat ist, geht das
kostenlos z. B. als **öffentlicher GitHub Gist** mit dem Inhalt von `PRIVACY.md`.

## Updates

Neue Version = neuer CI-Lauf (die Versionsnummer zählt automatisch hoch) → im Partner Center eine
neue Einreichung mit dem neuen Paket.
