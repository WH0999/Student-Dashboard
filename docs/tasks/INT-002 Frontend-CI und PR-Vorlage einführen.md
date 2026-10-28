---
projekt: Student Dashboard
typ: Aufgabe
phase: "[[04 Entwicklungssetup]]"
status: Erledigt
verantwortlich:
  - Kristian
prioritaet: Hoch
faellig:
erstellt: 2026-10-25
bereich: Integration
branch: frontend
pull_request: https://github.com/WH0999/Student-Dashboard/pull/3
tags:
  - aufgabe
  - ci-cd
---

# INT-002 Frontend-CI und PR-Vorlage einführen

## Beschreibung

Die erste Produktpipeline über den dauerhaften Frontendbranch nach `main` bringen. Grundlage: [[CI-CD - Konzept]] und [[GitHub - Branch Rules und CI-CD Walkthrough]]. Vor Beginn genau eine verantwortliche Person zuweisen und mit einer bereits laufenden Frontendaufgabe abstimmen.

## Fertig, wenn

- [x] `.github/workflows/ci.yml` prüft jeden PR nach `main` und jeden Push nach `main` ohne Pfadfilter.
- [x] `Frontend checks` führt `npm ci`, Linting sowie den Build mit den bereits enthaltenen Typechecks aus.
- [x] `CI gate` läuft auch bei fehlgeschlagenen Abhängigkeiten und verlangt ausdrücklich deren Erfolg.
- [x] Node-Version ist festgelegt; Lockfile, minimale Tokenrechte, vollständige Action-SHAs, Timeouts und PR-Concurrency sind berücksichtigt.
- [x] PR-Vorlage fordert Aufgabenlink, Verhalten, tatsächliche Prüfergebnisse und Einschränkungen an.
- [x] Angemessene Updatepflege für npm und Actions ist eingerichtet bzw. begründet abgegrenzt.
- [x] Absichtlich fehlerhafter PR ist rot; korrigierter Stand und Main-Lauf sind grün, Links dokumentiert.
- [x] PR von der anderen Person geprüft und per Merge Commit integriert; Aufgabenstatus und Reviewnachweis aktualisiert.

## Abhängigkeiten

Actions-Berechtigungen durch den Repositoryeigentümer vorbereiten. Main-PR-Schutz kann bereits aktiv sein; den Pflichtcheck erst nach einem realen Lauf in [[ORG-001 GitHub-Regeln aktivieren und prüfen]] auswählen. Backendtests sind in dieser ersten Stufe noch kein vorgetäuschter Prüfumfang.

## Nachweise

### Abnahme am 28.10.2026

Umsetzung und lokale Prüfung: Kristian. Review: Julian (`KleinBuli`). [PR #3](https://github.com/WH0999/Student-Dashboard/pull/3) wurde von Julian für Commit `ff069d7e1c60cc19bb3fe462c9cd69d6092154f0` freigegeben und als Merge Commit `785eb66a698d731cb09a374e4d87394f250f0b7f` nach `main` übernommen. [PR #9](https://github.com/WH0999/Student-Dashboard/pull/9) dokumentiert die anschließende Abnahme des Qualitätsgates.

| Prüfung | Ergebnis und Nachweis |
| --- | --- |
| Lokale Prüfungen | Kristian bestätigte erfolgreiche npm-Installation, ESLint und Build einschließlich Typechecks |
| PR- und Main-CI | [PR-Lauf erfolgreich](https://github.com/WH0999/Student-Dashboard/actions/runs/40734912275); [Main-Lauf nach PR #3 erfolgreich](https://github.com/WH0999/Student-Dashboard/actions/runs/40736478666) |
| Versionen und Rechte | Node `24.14.1` über `.node-version`, versioniertes npm-Lockfile, explizit `contents: read`, Checkout ohne persistierte Zugangsdaten, Actions auf vollständigen Commit-SHAs |
| Ablauf | PRs nach `main` und Pushes nach `main`, keine Pfadfilter, endliche Job-Timeouts und Abbruch veralteter PR-Läufe |
| PR-Vorlage und Updates | PR-Vorlage enthält Task, Behavior, Validation und Limitations; wöchentliche npm-/Actions-Updates mit gruppierten Minor-/Patchupdates |
| Negativtest | Absichtlicher TypeScript-Fehler in PR #9 erzeugte [rote Frontend checks und rotes CI gate](https://github.com/WH0999/Student-Dashboard/actions/runs/40738575809); Merge gesperrt |
| Korrektur und Reviewpflicht | Nach Entfernen des Fehlers [beide Checks erfolgreich](https://github.com/WH0999/Student-Dashboard/actions/runs/40741543919), ohne Review blieb der Merge gesperrt. Ein späterer Commit verwarf Julians frühere Zustimmung; nach erneuter Freigabe wurde PR #9 gemergt |
| Main nach Abnahme | [Main-CI nach PR #9 erfolgreich](https://github.com/WH0999/Student-Dashboard/actions/runs/40745730097) |
| Abschließender Integrationsstand | [Main-CI nach Backendintegration erfolgreich](https://github.com/WH0999/Student-Dashboard/actions/runs/40757029891); `main`, `frontend` und `backend/main` stehen nach dem Branchabgleich auf `b11b312c0fd7cfbfab4e602ca1ccadcb9e6fc2eb` |

### Abgrenzung

Das Frontend hat weiterhin kein automatisiertes Anwendungstestskript. Die aktuelle CI prüft dort Linting, Typen und Build; neue UI-Funktionen erhalten passende Tests. Installerbau und Veröffentlichung bleiben [[INT-004 Desktop-Auslieferung und Releaseablauf umsetzen]].
