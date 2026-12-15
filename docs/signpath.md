# Kostenlose Code-Signatur mit SignPath (Open Source)

Mit einer Signatur verschwindet die Windows-Warnung „Der Computer wurde durch Windows geschützt“.
SignPath signiert Open-Source-Projekte kostenlos. Alles Technische liegt schon im Repo
(`.github/workflows/release.yml`, `.signpath/artifact-configuration.xml`,
`CODE_SIGNING_POLICY.md`, `PRIVACY.md`). Die Schritte mit 👤 gehen nur mit deinem Konto.

## 1. 👤 Repository öffentlich machen

GitHub → Repository → **Settings → General → ganz unten „Danger Zone“ → Change visibility →
Public**.

- Vorher geprüft: Im Code und in der Git-Historie stehen keine Zugangsdaten, keine E-Mail und keine
  Spieler-IDs. Sichtbar sind nur dein GitHub-Name (steht ohnehin in der Repo-Adresse) und ein
  Beispielpfad `E:\RSI` in zwei alten Commits.
- Nebeneffekt: GitHub Actions ist für öffentliche Repos **unbegrenzt kostenlos**, auch die
  Windows-Builds. Die Layout-Galerie auf GitHub Pages geht dann automatisch online.

## 2. Erste Veröffentlichung

SignPath nimmt nur Projekte, die schon veröffentlicht sind. Nach dem Mergen der PRs einen Tag
setzen, z. B. `v0.1.0` (sag mir Bescheid, ich lege ihn an). Der Workflow **Release** baut dann
einen Release-Entwurf mit den (noch unsignierten) Dateien; den auf GitHub veröffentlichen.

## 3. 👤 Bei SignPath bewerben

<https://signpath.org/apply> ausfüllen:

| Feld | Eintrag |
|---|---|
| Project name | Screen Citizen |
| Repository | `https://github.com/RawrtexX/screen-citizen` |
| License | GPL-3.0-or-later |
| Description | Touch control panel for Star Citizen on tablets, phones and touch screens (unofficial fan tool) |
| Code signing policy | `https://github.com/RawrtexX/screen-citizen/blob/main/CODE_SIGNING_POLICY.md` |

Die Prüfung dauert meist einige Tage bis wenige Wochen.

## 4. Nach der Zusage einrichten

Im SignPath-Konto (Link kommt per Mail):

1. Projekt mit dem Kürzel `screen-citizen` anlegen, „Trusted build system“ **GitHub.com** verbinden.
2. Artefakt-Konfiguration `windows` anlegen, Inhalt aus `.signpath/artifact-configuration.xml`.
3. Signier-Richtlinien `test-signing` und `release-signing` (die zweite mit dir als Approver).
4. Unter *Users* einen CI-Benutzer anlegen und einen **API-Token** erzeugen.

In GitHub → **Settings → Secrets and variables → Actions**:

| Art | Name | Wert |
|---|---|---|
| Secret | `SIGNPATH_API_TOKEN` | der API-Token |
| Variable | `SIGNPATH_ORGANIZATION_ID` | Organisations-ID aus SignPath |

## 5. Signierte Version veröffentlichen

Tag setzen (z. B. `v0.2.0`) → der Workflow schickt die Dateien zu SignPath → du bekommst eine Mail
und gibst die Signatur frei → der Release-Entwurf enthält die signierten Dateien.
