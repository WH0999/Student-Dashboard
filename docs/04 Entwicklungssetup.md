---
projekt: Student Dashboard
typ: Phase
phase: Entwicklungssetup
reihenfolge: 4
status: Entwurf
verantwortlich: []
erstellt: 2026-10-23
tags:
  - projektverwaltung
  - entwicklungssetup
---

# Entwicklungssetup

## Git/GitHub einrichten

Repository: [WH0999/Student-Dashboard](https://github.com/WH0999/Student-Dashboard).

### Werkzeuge und lokale Laufzeit

- Git und GitHub für Versionsverwaltung und Reviews
- VS Code als Entwicklungsumgebung
- Node.js und npm für das Frontend
- Rustup, Cargo, Rustfmt und Clippy für das Backend
- SQLite und SQLx für die lokale Datenbank
- Obsidian für Dokumentation und Aufgabenverwaltung

Einheitliche Versionen von Node und Rust festlegen. Lockfiles versionieren, damit beide Entwickler mit den gleichen Abhängigkeiten arbeiten.

Frontend starten:

```sh
npm --prefix frontend ci
npm --prefix frontend run dev
```

Backend in einem zweiten Terminal starten:

```sh
cd backend
cargo run --locked
```

SQLite benötigt keinen zusätzlichen Datenbankserver. Die lokale API soll über `127.0.0.1:8081` erreichbar sein.

## Branching-Strategie definieren

| Branch | Zweck |
| --- | --- |
| main | Integrierter Produktcode |
| backend/main | Backend-Entwicklung |
| frontend | Frontend-Entwicklung |
| organisation/resources | Dokumentation und Projektorganisation |

- Separate Worktrees für Entwicklung und Organisation nutzen.
- Vor Arbeitsbeginn Git-Status prüfen und Änderungen synchronisieren.
- Code über Pull Requests nach Main integrieren. Die andere Person prüft die Änderungen vor dem Merge.
- Main vor neuen Codeaufgaben in den jeweiligen Arbeitsbranch übernehmen.
- Die dauerhaften Arbeitsbranches nach dem Merge weiterverwenden.
- Den Organisationsbranch nicht in die Codebranches mergen.
- Keine Force-Pushes auf gemeinsam genutzten Branches.

Details: [[Git und Obsidian]] und [[Git und Obsidian - Anleitung]].

## Issue-Board / Kanban aufsetzen

- Aufgaben in [[Todos.base|Kanban]] verwalten.
- Ansichten nach Person und Arbeitsbereich.
- Jede Aufgabe erhält Ziel, Akzeptanzkriterien, Priorität, zuständige Person und gegebenenfalls den zugehörigen Branch.
- Pro Person höchstens eine Aufgabe gleichzeitig bearbeiten.
- Blockaden und offene Fragen direkt in der Aufgabe dokumentieren.

Details: [[Kanban Konzept]].

## Coding Guidelines festlegen

### Gemeinsame Regeln

- Verständliche Bezeichner und kleine Funktionen mit klarer Verantwortung.
- Änderungen auf die jeweilige Aufgabe begrenzen.
- Oberfläche, Fachlogik, Datenhaltung und externe Anbindungen voneinander trennen.
- Englische Codebezeichner, fachliche Dokumentation auf Deutsch.
- Kommentare für Entscheidungen und nicht offensichtliche Zusammenhänge.
- Keine Zugangsdaten, persönlichen Daten, Abhängigkeiten oder Builddateien committen.

### TypeScript, React und Electron

- Einheitliche Formatierung mit Prettier; ESLint und React-Hooks-Regeln einhalten.
- Schnittstellen und Zustände typisieren. Ausnahmen wie `any` vermeiden.
- Darstellung und wiederverwendbare Logik trennen.
- Ladezustände, Fehlermeldungen und Tastaturbedienung berücksichtigen.
- Privilegierte Funktionen im Electron-Main-Prozess kapseln und über eine typisierte Preload-Schnittstelle bereitstellen.

### Rust, HTTP und SQLite

- Formatierung mit Rustfmt; Clippy als zusätzliche Qualitätsprüfung.
- Fehler mit `Result` und `Option` behandeln. Für erwartbare Fehler keine Panik auslösen.
- Gemeinsamen Zustand kontrolliert übergeben.
- Eingaben an den Schnittstellen validieren.
- SQL-Parameter binden und Fremdschlüssel nutzen.
- Schemaänderungen über neue Migrationen umsetzen.
- Externe Abfragen mit Zeitlimits und Fehlerbehandlung absichern.

### Lokale Prüfungen

Frontend:

```sh
npm --prefix frontend ci
npm --prefix frontend run lint
npm --prefix frontend run build
```

Backend:

```sh
cd backend
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo build --locked
```

Fachliche Tests der betroffenen Funktionen ebenfalls lokal ausführen. Für reine Dokumentationsänderungen genügt die Prüfung von Inhalt und Verlinkungen.

## CI/CD vorbereiten

Die CI soll bei Pull Requests nach Main, Änderungen auf Main und manueller Ausführung laufen.

| Job | Prüfungen |
| --- | --- |
| Frontend checks | Installation, Lint, Typecheck und Build. Die Aufnahme der Frontendtests in die CI ist geplant. |
| Backend checks | Formatierung, Clippy, Tests, Build, HTTP-Smoke-Test |
| CI gate | Nur erfolgreich, wenn alle Pflichtjobs erfolgreich sind |

GitHub-Regeln:

- Main-Änderungen nur über Pull Requests.
- Eine Zustimmung der anderen Person erforderlich.
- Reviewdiskussionen vor dem Merge lösen.
- Neue Commits erfordern eine erneute Zustimmung.
- Erfolgreiches CI-Gate und aktueller Main-Stand als Pflicht.
- Merge Commit verwenden; dauerhafte Arbeitsbranches nicht automatisch löschen.
- Branches vor Löschen und Force-Push schützen.

Dependabot für npm, Cargo und GitHub Actions einplanen. Sicherheitsprüfungen, Paketierung und Veröffentlichung in der Pipeline berücksichtigen.

Details: [[CI-CD Konzept]] und [[GitHub - Branch Rules und CI-CD Walkthrough]].

## Definition of Done definieren

Eine Aufgabe gilt als abgeschlossen, wenn:

- Akzeptanzkriterien erfüllt sind.
- Betroffene Funktionen und Fehlerfälle getestet wurden.
- Dokumentation angepasst ist.
- Die andere Person die Änderung geprüft hat.
- Bei Codeänderungen der Pull Request erfolgreich geprüft und nach Main integriert wurde.

Verbindliche Statusübergänge: [[Git und Obsidian#5. Status und Definition of Done]].
