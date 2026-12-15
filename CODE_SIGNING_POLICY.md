# Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org).

## What is signed

Only Windows release files built by GitHub Actions from this repository
(`.github/workflows/release.yml`): the desktop app `screen-citizen.exe`, the server
`screen-citizen-server.exe` and the installer `Screen Citizen_*_x64-setup.exe`. Nothing is signed
that was built on a personal computer.

## Team roles

| Role | Members |
|---|---|
| Committers and reviewers | [RawrtexX](https://github.com/RawrtexX) |
| Approvers | [RawrtexX](https://github.com/RawrtexX) |

Every change goes through a pull request that is reviewed before merge. Every signing request for
a release is approved manually by an approver.

## Privacy

This program will not transfer any information to other networked systems unless specifically
requested by the user or the person installing or operating it. See [PRIVACY.md](PRIVACY.md):
it connects only to devices in the user's own home network and, for the optional trade/mining
widgets, fetches public price data from UEX.

---

**Deutsch:** Kostenlose Code-Signatur durch SignPath.io, Zertifikat von der SignPath Foundation.
Signiert werden nur Release-Dateien, die GitHub Actions aus diesem Repository baut; jede
Signatur einer Veröffentlichung wird von Hand freigegeben.
