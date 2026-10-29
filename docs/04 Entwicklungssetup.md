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

**Prüfstand: 29.10.2026.** Grundlage sind der integrierte Produktstand `b11b312` auf `main`, die damit übereinstimmenden Branchspitzen von `backend/main` und `frontend`, der vorhandene Vault und die aktiven GitHub-Regeln. Der historische Produktcode auf `organisation/resources` ist keine Grundlage für die folgenden Setupangaben. Die älteren Bestandsaufnahmen in den Detailkonzepten bleiben als datierte Historie lesbar; für den aktuellen CI-Stand gelten deren Aktualisierungen vom 28.10.2026 und die unten verlinkten Aufgabennachweise.

## Git/GitHub einrichten

[WH0999/Student-Dashboard](https://github.com/WH0999/Student-Dashboard)

Kurzer Einstieg für Julian: [[Obsidian - Einstieg für Julian]].

### Werkzeuge und lokale Laufzeit

| Bestandteil | Vorhandene Einrichtung |
| --- | --- |
| Frontend | React und TypeScript in Electron, Entwicklung und Build über Electron Vite unter `frontend/` |
| Node.js | `24.14.1`, festgelegt in `.node-version` im Hauptordner des Produktcodes; dieselbe Datei verwendet die CI |
| Backend | Rust mit Axum und Tokio unter `backend/`; Rustup wählt dort über `rust-toolchain.toml` Rust `1.99.1` mit `rustfmt` und `clippy` |
| Datenbank | SQLite über SQLx; Datenbank wird beim Backendstart angelegt, eingebettete Migrationen aus `backend/migrations/` werden angewendet. Ein separater Datenbankserver ist nicht erforderlich |
| Editor | VS Code; das Frontend enthält Empfehlungen für ESLint und Prettier sowie EditorConfig |
| Dokumentation | Obsidian-Vault unter `docs/` auf `organisation/resources`; Aufgaben und Ansichten in [[Todos.base]] |

Voraussetzungen sind Git, die festgelegte Node-Version mit npm sowie Rustup und die passende native Buildumgebung für Rust und Electron auf dem Entwicklungsrechner. Abhängigkeiten werden anhand von `frontend/package-lock.json` und `backend/Cargo.lock` installiert; beide Lockfiles bleiben versioniert.

Im aktuellen Codeworktree mit integriertem Main-Stand:

```sh
# Terminal 1, vom Hauptordner des Codeworktrees aus
npm --prefix frontend ci
npm --prefix frontend run dev
```

```sh
# Terminal 2, vom Hauptordner desselben Codeworktrees aus
cd backend
cargo run --locked
```

Das Backend lauscht ausschließlich auf `127.0.0.1:8081`. Ein einfacher Startnachweis ist `curl --fail http://127.0.0.1:8081/`; erwartet wird `Dashboard API by Kristian & Julian`. Die fachlichen Routen sind profilbezogen und haben derzeit kein `/api/v1`-Präfix; der Abgleich steht in [[03 Lösungskonzept]] und [[Student Dashboard HTTP API]]. Ein belegter Port führt zu einem Startfehler und muss vor einem erneuten Versuch freigegeben werden.

`dashboard.db` entsteht derzeit relativ zum Arbeitsverzeichnis des Backendprozesses, beim obigen Aufruf also unter `backend/`. Datenbankdateien samt WAL-/SHM-Dateien sind dort ignoriert. Entwicklung und Tests verwenden keine persönlichen Produktivdaten. Der Speicherort im Benutzerverzeichnis und die automatische Prozesssteuerung durch Electron sind Ziel der noch offenen Desktopintegration, kein vorhandener Setupschritt. Das aktuelle Frontend ist ein Gerüst mit Zähler; das parallele Starten beider Prozesse weist noch keine fachliche Integration nach.

## Branching-Strategie definieren

Die Arbeitsweise ist in [[Zusammenarbeit mit Git und Obsidian - Konzept]] festgelegt. Die Einrichtung und die täglichen Befehle stehen in [[Zusammenarbeit mit Git und Obsidian - Anleitung]].

- Aufgaben und Projektdokumentation auf `organisation/resources` im eigenen Organisationsworktree pflegen.
- Code parallel auf `backend/main` bzw. `frontend` in getrennten Worktrees bearbeiten und über geprüfte Pull Requests nach `main` integrieren.
- Die vorhandenen dauerhaften Branches übernehmen. `backend/main` ist seit der Abstimmung am 25.10.2026 der dauerhafte Backendbranch. Die Inhalte der älteren Branches `backend/http` und `backend/profiles` wurden für die Backendintegration geprüft; Umfang und Grenzen stehen in [[INT-003 Backend-CI integrieren#Abschließende Abnahme]]. Aus ihrer weiterhin vorhandenen Historie wird kein erneuter Mergeauftrag abgeleitet.

Für die tägliche Arbeit gelten [[Zusammenarbeit mit Git und Obsidian - Konzept#6. Verbindlicher Ablauf pro Aufgabe]] und [[Zusammenarbeit mit Git und Obsidian - Konzept#8. Synchronisation und Konflikte]]: vor Änderungen Git-Status prüfen, eigene Remote-Änderungen mit `git pull --ff-only` holen und vor einer neuen Codeaufgabe `origin/main` in den Codebranch integrieren. Lokale Änderungen vor einem Branchwechsel erhalten. Veröffentlichte Codehistorie wird durch Merge fortgeführt; kein Rebase oder Force-Push auf gemeinsam verwendete Codebranches.

Die GitHub-Regeln sind eingerichtet und abgenommen:

- `main` verlangt einen PR, eine aktuelle Zustimmung der anderen Person, gelöste Reviewdiskussionen, einen aktuellen Main-Stand im PR und den erfolgreichen Pflichtcheck `CI gate`. Neue Commits verwerfen bestehende Zustimmungen.
- Nur Merge Commits sind als Mergeverfahren zugelassen. Die dauerhaften Arbeitsbranches werden nach einem Merge weiterverwendet; automatische Branchlöschung ist ausgeschaltet.
- `main` sowie `frontend`, `backend/main` und `organisation/resources` sind gegen Löschen und Force-Push geschützt. Normale direkte Arbeitscommits bleiben auf den drei Arbeitsbranches erlaubt.
- Der Organisationsbranch wird nicht in die Codebranches oder nach `main` gemergt. Größere fachliche Dokumentationsänderungen benötigen die dokumentierte Prüfung der anderen Person gemäß dem Zusammenarbeitskonzept.

Nachweise und Prüfgrenzen: [[ORG-001 GitHub-Regeln aktivieren und prüfen]].

## Issue-Board / Kanban aufsetzen

[[Todos.base]]

Aufgabenstruktur: [[Kanban Konzept]]. Die vorhandene Base enthält die Ansichten „Alle Aufgaben“, „Kristian“, „Julian“, „Frontend“, „Backend“ sowie „Organisation & Integration“. Aufgabenstatus wird ausschließlich in den Markdown-Dateien unter `docs/tasks/` gepflegt; GitHub Issues oder Projects führen keinen zweiten Aufgabenstatus.

Vor dem Start müssen Ziel, überprüfbare Abnahmekriterien, Bereich, Branch, Priorität und genau eine verantwortliche Person feststehen. Pro Person wird höchstens eine Aufgabe gleichzeitig bearbeitet. Blockaden werden mit Ursache und nächstem Schritt in der Aufgabe dokumentiert; die genauen Statusregeln stehen im Zusammenarbeitskonzept.

## Coding Guidelines festlegen

Die folgenden Regeln gelten für neue und geänderte Stellen. Sie beschreiben den Arbeitsmaßstab; daraus folgt keine Behauptung, dass der gesamte Bestand bereits entsprechend überarbeitet ist.

### Gemeinsame Regeln

- Kleine, fachlich zusammenhängende Änderungen mit verständlichen Namen und klarer Verantwortung pro Funktion oder Komponente. Bestehende englische Codebezeichner beibehalten; fachliche Dokumentation auf Deutsch schreiben.
- Oberfläche, HTTP-Verarbeitung, Fachlogik, externe Datenquellen und Speicherung getrennt halten. Vorhandene Module erweitern, bevor neue Abstraktionen oder zusätzliche Bibliotheken eingeführt werden. Design Patterns nur für einen konkreten Bedarf einsetzen.
- Kommentare erklären Entscheidungen und Randfälle. Öffentliche Rust-Schnittstellen dokumentieren; API-, Schema- und Verhaltensänderungen einschließlich Einschränkungen im Vault nachführen.
- Zugangsdaten, persönliche SQLite-Daten, `node_modules/`, `target/` und Buildausgaben nicht committen. Vor jedem Commit den tatsächlichen Diff auf fachfremde Änderungen prüfen.

### TypeScript, React und Electron

- `frontend/.editorconfig` und `.prettierrc.yaml` verwenden: UTF-8, LF, zwei Leerzeichen, einfache Anführungszeichen, keine Semikolons, keine abschließenden Kommata und Zielbreite 100 Zeichen. Vorhandenen Stil durch Prettier anwenden; großflächige Formatänderungen von fachlichen Änderungen trennen.
- ESLint einschließlich React-Hooks-Regeln einhalten. Props, Zustände und Schnittstellen passend typisieren; neue pauschale `any`-Typen oder `@ts-ignore`-Ausnahmen vermeiden. Nötige Ausnahmen eng begrenzen und begründen.
- React-Komponenten stellen Ansichten und Interaktion dar. Externe Abfragen und wiederverwendbare Zustandslogik aus umfangreichen Darstellungskomponenten herauslösen. Lade-, Leer- und Fehlerzustände berücksichtigen; semantische Bedienelemente und Tastaturbedienbarkeit gemäß [[03 Lösungskonzept#Barrierefreiheit berücksichtigen]] vorsehen.
- Privilegierte Electron-Funktionen im Main-Prozess halten und über eine kleine, typisierte Preload-Schnittstelle bereitstellen. IPC-Eingaben und externe Linkziele prüfen. Die vorhandene Vorlage mit `sandbox: false` und ungeprüftem `shell.openExternal(details.url)` gilt nicht als abgeschlossene Sicherheitsprüfung; vor Auslieferung gezielt härten und testen.

### Rust, HTTP und SQLite

- `cargo fmt` mit `backend/rustfmt.toml` verwenden: vier Leerzeichen, keine Tabs, Zielbreite 100 Zeichen. Clippy läuft für alle Targets und Features mit `-D warnings`; Ausnahmen nur eng begrenzt und mit Begründung.
- Vorhandene Struktur fortführen: `http/routes` für Handler, `profile`, `subjects` und `lectures` für Fachlogik, `storage` für Datenbank und Zustand. Gemeinsamen Zustand über den vorhandenen `Arc<AppState>` übergeben, statt versteckte globale Abhängigkeiten einzuführen.
- Erwartbare Fehler mit `Result`, `Option` und passenden HTTP-Statuscodes behandeln. Kein neues `unwrap()` oder `expect()` für normale Eingabe-, Netzwerk- oder Speicherfehler im Produktpfad. In Tests dürfen sie eindeutige Vorbedingungen ausdrücken.
- Eingaben an der API-Grenze prüfen: erforderliche Felder, IDs, Längen, Datumswerte und Zugehörigkeit eines Fachs zum Profilkurs. Profilzuordnung ersetzt keine Authentifizierung. Datenbankdetails und persönliche Inhalte nicht in Clientfehlermeldungen ausgeben. Das Fehlerformat ist im Bestand noch nicht über alle Handler einheitlich; Änderungen müssen mit [[Student Dashboard HTTP API]] abgeglichen werden.
- SQL-Werte als gebundene Parameter übergeben, nicht in SQL-Strings einsetzen. Schemaänderungen über neue SQLx-Migrationen vornehmen; bereits gemeinsam verwendete Migrationen nicht nachträglich umdeuten. Fremdschlüssel und Beziehungen mit isolierten Testdaten prüfen.
- Externe Antworten nicht ungeprüft übernehmen. Netzwerkfehler und Zeitüberschreitungen behandeln; automatisierte Tests mit kontrollierten Daten statt mit der Verfügbarkeit externer Anbieter koppeln.

### Lokale Prüfungen

Im Hauptordner des aktuellen Codeworktrees:

```sh
npm --prefix frontend ci
npm --prefix frontend run lint
npm --prefix frontend run build
```

`build` führt beide Typechecks für Main/Preload und Renderer aus und baut anschließend mit Electron Vite. Zum Formatieren geänderter Frontenddateien Prettier mit der vorhandenen Konfiguration verwenden; `npm --prefix frontend run format` formatiert den gesamten Frontendordner und verlangt deshalb eine anschließende Diffkontrolle. Eine separate verpflichtende Prettier-Prüfung gibt es in der CI derzeit nicht.

Im Backendordner, damit Rustup die festgelegte Toolchain auswählt:

```sh
cd backend
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo build --locked
```

`cargo fmt --all` wendet die Formatierung vor der Prüfung an. Für eine reine Dokumentationsänderung sind Codebuilds nicht erforderlich; stattdessen Inhalt, interne Links, unveränderte Bewertungsmatrix und Diff prüfen. Bei Codeänderungen die betroffenen Prüfungen lokal ausführen und die vollständige PR-CI abwarten. Nicht ausgeführte Prüfungen ausdrücklich benennen. Funktionsänderungen erhalten passende Tests; fehlende Frontend-Testinfrastruktur wird zusammen mit echten Testfällen eingeführt, statt Build und Typecheck als Funktionstests auszugeben.

## CI/CD vorbereiten

Konzept: [[CI-CD - Konzept]]. Konkrete GitHub-Einstellungen und Reihenfolge: [[GitHub - Branch Rules und CI-CD Walkthrough]].

### Abgeschlossene Einrichtung

[[INT-002 Frontend-CI und PR-Vorlage einführen]], [[INT-003 Backend-CI integrieren]] und [[ORG-001 GitHub-Regeln aktivieren und prüfen]] sind erledigt. Der Produktcode enthält `.github/workflows/ci.yml`, eine PR-Vorlage und Dependabot-Konfiguration für npm, GitHub Actions und Cargo.

| Job | Tatsächlich ausgeführte Prüfungen |
| --- | --- |
| `Frontend checks` | `npm ci`, `npm run lint`, `npm run build` einschließlich beider Typechecks |
| `Backend checks` | Formatprüfung, Clippy, Rust-Tests und Build mit den oben angegebenen Optionen; anschließend HTTP-Smoke-Test der gebauten Binary |
| `CI gate` | Wertet beide Jobs aus und ist nur erfolgreich, wenn beide erfolgreich sind; auch ein fehlgeschlagener oder abgebrochener Pflichtjob darf kein grünes Gate ergeben |

Der Workflow läuft bei PRs nach `main`, Pushes auf `main` und manuell über `workflow_dispatch`, ohne Pfadfilter für den Pflichtworkflow. Normale Pushes nur auf einen Arbeitsbranch lösen diese CI nicht automatisch aus. Die Jobs laufen auf Ubuntu 24.04; daraus folgt kein Nachweis für installierte Pakete auf Windows oder macOS.

Der [Main-Lauf zu `b11b312`](https://github.com/WH0999/Student-Dashboard/actions/runs/40757029891) vom 28.10.2026 ist erfolgreich. Bei der Bestandsaufnahme wurden Jobstatus und Backendlog erneut gelesen: 13 API-, 2 Profil-, 4 Stundenplan- und 7 Speichertests, insgesamt **26 erfolgreiche Backendtests**, sowie `HTTP smoke test passed.`. Die Tests verwenden isolierte In-Memory-Datenbanken mit den Produktmigrationen. Der Smoke-Test startet die Binary in einem temporären Ordner, prüft Bereitschaft und `GET /` auf Port 8081 einschließlich Antworttext und beendet den Prozess anschließend. Details und nachgewiesene Fehlversuche stehen in den Aufgaben; Schutztests müssen nicht routinemäßig wiederholt werden.

### Noch offene Erweiterungen

- Automatisierte Frontend-Funktions-, Komponenten- und E2E-Tests fehlen. Auch Testabdeckung und Barrierefreiheit sind durch die vorhandenen CI-Jobs nicht nachgewiesen.
- Dependabot erstellt Updatevorschläge; ein verpflichtender umfassender Vulnerability-Scan ist damit nicht eingerichtet.
- Die CI prüft weder die Live-Verfügbarkeit der externen Stundenplanquelle noch die fachliche Frontend-/Backendintegration.
- Rust-Bundling, Electron-Prozesssteuerung, benutzerspezifischer SQLite-Pfad, Installationsprüfung und Releaseablauf bleiben [[INT-004 Desktop-Auslieferung und Releaseablauf umsetzen]]. Vorhandene Electron-Builder-Skripte ergeben noch kein vollständiges Desktop-Paket. Windows x64 ist weiterhin ein Vorschlag für die erste Zielplattform.

## Definition of Done definieren

Die verbindlichen Statusübergänge und Abschlusskriterien stehen unter [[Zusammenarbeit mit Git und Obsidian - Konzept#5. Status und Definition of Done]].

Für die Anwendung auf eine konkrete Aufgabe wird vor dem Abschluss geprüft:

- Abnahmekriterien sind erfüllt; neue Funktionalität und relevante Fehlerfälle sind angemessen getestet. Bei komponentenübergreifenden Änderungen ist die Integration geprüft.
- Passende lokale Prüfungen sind erfolgreich und mit Ergebnis dokumentiert. Bei Code ist die PR-CI einschließlich `CI gate` grün; verbleibende manuelle Prüfungen und nicht ausgeführte Tests sind sichtbar.
- Diff ist auf unbeabsichtigte Dateien, persönliche Daten, Zugangsdaten und unnötige Abhängigkeiten geprüft. Betroffene Dokumentation und bekannte Einschränkungen sind aktuell.
- Die andere Person hat Ergebnis und Kriterien geprüft; Nachweis steht im PR bzw. in der Organisationsaufgabe. Größere Dokumentationsänderungen bleiben bis zu dieser Prüfung Entwurf.
- Erforderliche Code-PRs sind mit Merge Commit nach `main` integriert und der Main-Lauf ist kontrolliert. Danach Aufgabe im Vault auf `Erledigt` setzen und die Codebranches spätestens vor der nächsten Aufgabe aus `origin/main` aktualisieren. Während eines offenen PRs keine unabhängige Folgeaufgabe auf demselben dauerhaften Codebranch beginnen.

Ein Release erfordert zusätzlich den geprüften Desktop-Kandidaten aus INT-004. Ein grünes `CI gate` allein schließt diese Auslieferungsaufgabe nicht ab.
