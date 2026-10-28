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
bereich: Organisation
branch: organisation/resources
pull_request:
tags:
  - aufgabe
  - github
---

# ORG-001 GitHub-Regeln aktivieren und prüfen

## Beschreibung

Der Repositoryeigentümer führt [[GitHub - Branch Rules und CI-CD Walkthrough]] aus; die andere Person prüft den resultierenden Ablauf. GitHub Pro und `backend/main` als dauerhafter Backendbranch sind bestätigt. Vor Beginn Verantwortlichkeit setzen.

## Fertig, wenn

- [x] Beide Personen haben den nötigen Zugriff; Reviewer hat Schreibrechte oder höher.
- [x] Nur Merge Commits sind erlaubt; automatisches Löschen der dauerhaften Branches ist aus.
- [x] Actions-Rechte und Artefaktaufbewahrung sind bewusst eingestellt.
- [x] `main-quality-gate` gilt aktiv für `main`: kein regulärer Bypass, keine Force-Pushes/Löschungen, PR-Pflicht, eine Zustimmung, veraltete Zustimmungen verwerfen, Diskussionen lösen.
- [x] Nach [[INT-002 Frontend-CI und PR-Vorlage einführen]] ist der tatsächlich erzeugte `CI gate` Pflicht; aktueller Main-Stand wird verlangt.
- [x] `persistent-branches` schützt exakt `frontend`, `backend/main` und `organisation/resources` gegen Löschen/Force-Push; direkte normale Commits bleiben erlaubt.
- [x] Tests aus dem Walkthrough belegen verweigerten Main-Direktpush, blockierten roten PR, fehlende Zustimmung und erneute Prüfung nach neuem Commit.
- [x] Erfolgreicher Ablauf inklusive Main-CI und Erhalt der dauerhaften Branches ist durch die andere Person geprüft.
- [x] Datum, Einstellungen und PR-/Actions-Nachweise sind hier dokumentiert; keine Prüfung wird nur aus einer Checkbox abgeleitet.

## Grenzen

Aufgabenstatus, inhaltlich richtige Reviews und Freigabe größerer Vaultänderungen bleiben Teamregeln. GitHub Pro im privaten Repository erzwingt keine Environment-Reviewer für Releases. Der Eigentümer kann Regeln weiterhin verwalten.

## Nachweise

Bei Erstellung waren die Ruleset-Liste leer und alle sechs Branches laut GitHub ungeschützt. Es wurden keine Einstellungen geändert oder Push-/Merge-Schutztests ausgeführt.

### Einrichtung und Prüfung am 28.10.2026

Einrichtung und lokale Befehle: Kristian. GitHub-Reviewer: Julian (`KleinBuli`). Repositoryzustand, Rulesets, PR-Reviews, Checks und der fehlgeschlagene Typecheck wurden im Walkthrough zusätzlich über GitHub gelesen. Collaborator-Zugriff und Actions-Einstellungen wurden von Kristian in der Oberfläche bestätigt; diese Einstellungsseiten wurden nicht unabhängig ausgelesen. Die Mergeoptionen wurden bei der Abschlussprüfung zusätzlich über Repository-Metadaten bestätigt: nur Merge Commits, kein Squash/Rebase, kein Auto-Merge und keine automatische Branchlöschung.

| Prüfung | Nachweis und Ergebnis |
| --- | --- |
| Frontend-CI eingeführt | [PR #3](https://github.com/WH0999/Student-Dashboard/pull/3), gemergt; [Main-CI erfolgreich](https://github.com/WH0999/Student-Dashboard/actions/runs/40736478666) |
| Main-Regel | [`main-quality-gate`](https://github.com/WH0999/Student-Dashboard/rules/26029195) aktiv für exakt `main`, Bypassliste leer; eine Zustimmung, stale approvals verwerfen, Diskussionen lösen, nur Merge Commits, Lösch- und Force-Push-Schutz |
| Pflichtcheck | `CI gate` mit GitHub Actions als Quelle; aktueller Basisbranch wird verlangt; keine Ausnahme bei Brancherstellung |
| Dauerhafte Branches | [`persistent-branches`](https://github.com/WH0999/Student-Dashboard/rules/26062033) aktiv für exakt `frontend`, `backend/main` und `organisation/resources`; nur Lösch- und Force-Push-Schutz, keine PR- oder Checkpflicht |
| Absichtlicher Typfehler | [PR #9](https://github.com/WH0999/Student-Dashboard/pull/9): `ci-gate-check.ts` wies einem `number` einen Text zu; [Frontend checks und CI gate fehlgeschlagen](https://github.com/WH0999/Student-Dashboard/actions/runs/40738575809). Log bestätigt TS2322; Merge gesperrt |
| Korrektur ohne Review | Testdatei entfernt, README ergänzt; [beide Checks erfolgreich](https://github.com/WH0999/Student-Dashboard/actions/runs/40741543919), Reviewliste leer und Merge weiter gesperrt |
| Neuer Commit nach Zustimmung | Julians Zustimmung für `6a903f2bcd7bbdc56e68be5a02e80244d556e608` wurde nach dem Dokumentationscommit `6831a5a581e3f6667e77576f7ce69650a726276f` als `DISMISSED` ausgewiesen; anschließend erneute Zustimmung für den neuen Commit |
| Erfolgreicher Abschluss des Test-PRs | PR #9 per Merge Commit integriert; Main-Commit `63a7783753c36899c2d4629d2cb35c89e225c6e6`; [Main-CI erfolgreich](https://github.com/WH0999/Student-Dashboard/actions/runs/40745730097) |
| Main-Direktpush | Lokaler Testbranch `codex/verify-main-push-protection` mit Commit `f3bb7ddcc755de3d71b7376f37d23890c4b5f9a5`, Elterncommit ist der genannte Main-Commit; einzige Änderung: neue Datei `branch-protection-check.md`. Kristian führte `git push origin HEAD:refs/heads/main` aus und übermittelte die Ablehnung `GH013` mit `Changes must be made through a pull request.` |
| Main nach Direktpush-Test | Über GitHub erneut geprüft: weiterhin `63a7783753c36899c2d4629d2cb35c89e225c6e6`; der Testcommit wurde nicht nach `main` übernommen |

### Abschließende Abnahme am 28.10.2026

- Kristian hat im Walkthrough ausdrücklich bestätigt, dass Julian die finale Gesamtabnahme einschließlich Main-CI und Erhalt der dauerhaften Branches vorgenommen hat. Diese zusätzliche Abnahme ist als Benutzerbestätigung dokumentiert; die GitHub-Reviews für PR #3, #9 und #11 sind separat nachgewiesen.
- `main-quality-gate` und `persistent-branches` wurden erneut über GitHub gelesen: beide aktiv, exakte Branchziele, keine Bypassakteure, PR-Pflicht mit einer Zustimmung und verpflichtendem `CI gate` aus GitHub Actions für `main`.
- Seit PR #11 verlangt das Gate Frontend- und Backenderfolg. Der absichtlich fehlerhafte Rust-Test blockierte ebenfalls den Merge; nach Entfernen des Tests sind [PR-CI](https://github.com/WH0999/Student-Dashboard/actions/runs/40755020048) und [Main-CI](https://github.com/WH0999/Student-Dashboard/actions/runs/40757029891) erfolgreich.
- `frontend`, `backend/main` und `organisation/resources` bestehen weiterhin. Die beiden Codebranches wurden auf den geprüften Main-Commit `b11b312c0fd7cfbfab4e602ca1ccadcb9e6fc2eb` aktualisiert und nach GitHub gepusht.
- Der lokale Direktpush-Testbranch ist entfernt; er wurde nicht als eigener Remote-Branch veröffentlicht.
- Der bewusste Dokumentationspush zum Abschluss auf `organisation/resources` teilt diese Nachweise und bestätigt den weiterhin erlaubten normalen Arbeitsweg auf dem Organisationsbranch.

### Prüfgrenzen

- Ein nach einem anderen Merge veralteter PR-Branch wurde nicht gesondert simuliert; die entsprechende Pflicht ist über das aktive Ruleset nachgewiesen.
- Lösch- und Force-Push-Schutz wurden anhand der aktiven Regeln kontrolliert, ohne diese destruktiven Vorgänge auszuprobieren.
- Actions-Rechte, Aufbewahrung und Tarifangabe bleiben durch Kristian bestätigte Oberflächeneinstellungen; daraus wird keine unabhängige API-Prüfung dieser Einstellungen abgeleitet.
- Desktop-Auslieferung und Releasefreigabe bleiben [[INT-004 Desktop-Auslieferung und Releaseablauf umsetzen]].
