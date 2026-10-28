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
branch: backend/main
pull_request: https://github.com/WH0999/Student-Dashboard/pull/11
tags:
  - aufgabe
  - ci-cd
---

# INT-003 Backend-CI integrieren

## Beschreibung

Den vorgesehenen Backendstand über `backend/main` nach `main` bringen und gleichzeitig die Rust-Prüfungen verbindlich an `CI gate` anschließen. Grundlage: [[CI-CD - Konzept#5. Qualitätsprüfungen]]. Verantwortlichkeit vor Beginn setzen.

## Fertig, wenn

- [x] Unterschiede und bereits enthaltene Änderungen aus `backend/http` und `backend/profiles` sind geprüft; Umfang der Übernahme ist dokumentiert.
- [x] Keine Rust-Buildausgaben oder fachfremden Vault-/Workspaceänderungen gelangen in den Main-Diff.
- [x] Aktueller Main-Stand einschließlich Frontend-CI ist in `backend/main` integriert.
- [x] Rust-Toolchain und Cargo-Lockfile sind versioniert; CI verwendet die festgelegte Toolchain.
- [x] `Backend checks` führt Formatprüfung, Clippy ohne unbegründete Warnungen, Tests und Build aus.
- [x] `CI gate` verlangt Frontend- und Backenderfolg; fehlendes erwartetes Backend scheitert sichtbar.
- [x] Vorhandene Funktionalität hat angemessene Tests; nach HTTP-Übernahme sind Start, Bereitschaft und Antwort auf `GET /` automatisch geprüft, Prozess wird zuverlässig beendet.
- [x] Defekter Backendtest blockiert den PR; korrigierter PR und Main-Lauf erfolgreich, Nachweise dokumentiert.
- [x] Review durch die andere Person und Merge Commit nach `main` sind erfolgt; Frontend kann den integrierten Main-Stand übernehmen.

## Abhängigkeiten

[[INT-002 Frontend-CI und PR-Vorlage einführen]], bestehende Backend-Bereinigung [[BE-003 Rust-Builddateien aus Git entfernen]] und geprüfter Umfang von [[BE-004 Lokalen HTTP-Server mit Axum aufsetzen]]. Die Aufgaben überschneiden sich; dafür zusammengehörigen PR-Umfang vereinbaren und Links teilen, keine Arbeiten doppelt erfassen.

## Nachweise

### Prüfstand am 28.10.2026

Implementierung und lokale Befehle: Kristian. Review: Julian (`KleinBuli`), Zustimmung für Commit `56c8d0b1aad6a0d44591bb3506ffaae21d5ae21b`. [PR #11](https://github.com/WH0999/Student-Dashboard/pull/11) von `backend/main` nach `main` ist als Merge Commit `b11b312c0fd7cfbfab4e602ca1ccadcb9e6fc2eb` integriert. Der PR umfasst die bereits vorhandene API-, SQLite-, Profil-, Stundenplan- und Fachentwicklung zusammen mit den CI-Prüfungen; sein Umfang ist größer als eine reine Workflowänderung.

| Prüfung | Ergebnis und Nachweis |
| --- | --- |
| Toolchain | `backend/rust-toolchain.toml` legt Rust `1.99.1`, Profil `minimal` und Komponenten `rustfmt`/`clippy` fest; die GitHub-Logs bestätigen Rust `1.99.1` |
| Lokale Prüfungen | Kristian bestätigte erfolgreiche Formatprüfung, Clippy mit `-D warnings`, Tests und Build mit den im Konzept festgelegten Befehlen |
| Workflow-Syntax | Die YAML-Datei wurde geparst; alle zehn Shellschritte wurden zusätzlich mit `bash -n` geprüft. Dabei wurden die Workflowbefehle nicht ausgeführt |
| Erster erfolgreicher PR-Lauf | [CI-Lauf 40753342162](https://github.com/WH0999/Student-Dashboard/actions/runs/40753342162): Frontend checks, Backend checks und CI gate erfolgreich |
| Vorhandene Backendtests | 26 erfolgreiche Tests: API 13, Profile 2, Schedule 4, Storage 7; keine fehlgeschlagenen oder ignorierten Tests in diesen vier Suiten |
| HTTP-Smoke-Test | Gebaute Binary wird in einem temporären Arbeitsordner mit eigener SQLite-Datenbank gestartet; begrenzte Bereitschaftsprüfung, `GET /` auf `127.0.0.1:8081`, Status 200 und Antwort `Dashboard API by Kristian & Julian`; der erfolgreiche Lauf protokolliert `HTTP smoke test passed.`. Der Cleanup-Code beendet den Prozess, wartet auf ihn und entfernt den temporären Ordner |
| Backend-Negativtest | Temporäre Datei `backend/tests/ci_gate_check.rs` mit `intentional_ci_gate_failure` und absichtlichem `panic!`; [CI-Lauf 40754533349](https://github.com/WH0999/Student-Dashboard/actions/runs/40754533349) bestätigt den erwarteten Testfehler. Formatprüfung und Clippy erfolgreich, Frontend grün, Backend und Gate rot; Merge gesperrt |
| Korrektur | Temporären Test entfernt; korrigierter Commit `56c8d0b1aad6a0d44591bb3506ffaae21d5ae21b` |
| Abschließender PR-Lauf | [CI-Lauf 40755020048](https://github.com/WH0999/Student-Dashboard/actions/runs/40755020048): alle drei Jobs erfolgreich, erneut 26 Backendtests erfolgreich und HTTP-Smoke-Test bestanden |
| Diff-Kontrolle | Alle 48 PR-Dateien über GitHub gelesen: keine Datei unter `docs/`, keine `target/`-Buildausgaben und keine temporäre Testdatei im resultierenden Diff. Das ist eine Umfangskontrolle, noch keine vollständige fachliche Codefreigabe |
| Updatepflege | Dependabot wurde um Cargo unter `/backend` erweitert; wöchentliche Prüfung mit gruppierten Minor-/Patchupdates. Frontend- und Backend-Testdokumentation wurden an den neuen CI-Umfang angepasst |

### Abschließende Abnahme

- Julian hat den aktuellen Integrationsstand in PR #11 freigegeben; die PR-Beschreibung enthält die tatsächlich erzielten positiven und negativen Prüfergebnisse.
- Der [Main-CI-Lauf nach dem Merge](https://github.com/WH0999/Student-Dashboard/actions/runs/40757029891) ist erfolgreich: Frontend checks, Backend checks und CI gate grün; erneut 26 erfolgreiche Backendtests und bestandener HTTP-Smoke-Test.
- Die beiden dauerhaften Codebranches wurden lokal per Fast-forward auf `b11b312c0fd7cfbfab4e602ca1ccadcb9e6fc2eb` gebracht und normal nach GitHub gepusht. Das Frontend enthält damit die integrierte Backendversion und denselben Workflow.
- Herkunftsprüfung: `backend/http` (`6e2814d`) enthält gegenüber dem gemeinsamen Vorgänger nur einen zusätzlichen Obsidian-Bereinigungscommit; die HTTP-Implementierung ist bereits über den integrierten Backendstand enthalten. `backend/profiles` (`e6dcbe3`) enthält einen älteren Profilgerüst- und einen Bereinigungscommit. Das Profilgerüst wurde im integrierten Stand durch `backend/src/profile/model.rs`, SQLite-Speicherung und Profiltests weiterentwickelt. Die alten Branchspitzen sind keine Vorfahren des Main-Commits; ihre Versionshistorie wird deshalb nicht fälschlich als vollständig gemergt bezeichnet. Alte Buildausgaben oder Vaultdateien wurden nicht erneut übernommen.
- Die Übernahme beschränkt sich auf den geprüften Umfang von PR #11; die älteren Arbeitsbranches bleiben erhalten.

### Prüfgrenzen und Folgearbeiten

- Fehlende Manifest-/Lock-/Toolchain-Dateien werden im Workflow ausdrücklich mit `test -f` abgelehnt; dieser separate Fehlerfall wurde nicht künstlich erzeugt.
- Prozess-Cleanup bei einem absichtlich fehlerhaften HTTP-Smoke-Test wurde nicht zusätzlich provoziert; geprüft sind der Cleanup-Code und der erfolgreiche Startup-/HTTP-Lauf.
- Live-Verfügbarkeit der Rapla-API, automatisierte Frontend-Anwendungstests und Desktop-Paketierung gehören nicht zu dieser CI-Abnahme.
