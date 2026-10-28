---
projekt: Student Dashboard
typ: Konzept
phase: Entwicklungssetup
status: Entwurf
verantwortlich:
  - Kristian
erstellt: 2026-10-25
tags:
  - ci-cd
  - github
  - qualitaetssicherung
---

# CI/CD – Konzept

Dieses Konzept ergänzt [[Zusammenarbeit mit Git und Obsidian - Konzept]]. Die Einrichtung steht in [[GitHub - Branch Rules und CI-CD Walkthrough]]. Die Branch-Entscheidung `backend/main` und GitHub Pro wurden am 25.10.2026 von Kristian bestätigt. Branchschutz und CI wurden inzwischen eingeführt und abgenommen; die Desktop-Auslieferung bleibt ein eigener Umsetzungsschritt.

## Umsetzungsstand am 28.10.2026

- [[INT-002 Frontend-CI und PR-Vorlage einführen]], [[INT-003 Backend-CI integrieren]] und [[ORG-001 GitHub-Regeln aktivieren und prüfen]] sind abgeschlossen. Einführung über [PR #3](https://github.com/WH0999/Student-Dashboard/pull/3), Gate-Abnahme über [PR #9](https://github.com/WH0999/Student-Dashboard/pull/9), Backendintegration über [PR #11](https://github.com/WH0999/Student-Dashboard/pull/11); Reviews durch Julian (`KleinBuli`).
- `main-quality-gate` verlangt PR, eine aktuelle Zustimmung, gelöste Reviewdiskussionen, aktuellen Main-Stand und `CI gate`. Das Gate wertet Frontend checks und Backend checks aus. `persistent-branches` schützt die drei dauerhaften Arbeitsbranches gegen Löschen und Force-Push.
- Node `24.14.1` und Rust `1.99.1` sind festgelegt. Die aktuelle CI führt Frontend-Linting/Typechecks/Build, Rust-Formatprüfung/Clippy/Tests/Build und einen HTTP-Smoke-Test aus. Dependabot prüft npm, GitHub Actions und Cargo.
- Der [Main-Lauf für Commit `b11b312`](https://github.com/WH0999/Student-Dashboard/actions/runs/40757029891) ist erfolgreich: 26 Backendtests plus HTTP-Smoke-Test. Beide dauerhaften Codebranches wurden mit diesem Stand abgeglichen. Absichtliche Frontend- und Backendfehler, fehlende bzw. verworfene Zustimmung und die Direktpush-Sperre wurden nachgewiesen.
- [[INT-004 Desktop-Auslieferung und Releaseablauf umsetzen]] bleibt im Backlog. Windows x64 ist weiterhin der Vorschlag für die erste Zielplattform. Frontend-Anwendungstests und ein vollständiges Desktop-Paket sind nicht Bestandteil der abgeschlossenen CI-Einführung.

Die Bestandsaufnahme vom 25.10.2026 bleibt unten als historischer Ausgangspunkt erhalten. Konkrete Prüfnachweise und verbleibende Prüfgrenzen stehen in den drei abgeschlossenen Aufgaben.

## 1. Ziel und Umfang

Jede Änderung nach `main` soll durch die *andere Person* geprüft werden und die automatischen Qualitätsprüfungen bestehen. Ein Release soll sich eindeutig einem geprüften Commit zuordnen lassen und die vollständige Desktop-Anwendung enthalten.

- **Continuous Integration (CI):** Automatisch installieren, statisch prüfen, testen und bauen. Fehlgeschlagene Pflichtprüfungen verhindern den Merge.
- **Continuous Delivery (CD):** Einen geprüften Stand als installierbares Paket bereitstellen und seine Veröffentlichung bewusst freigeben.
- **Produktbetrieb:** Electron und die Rust-API laufen lokal beim Nutzer. (SQLite speichert persönliche Daten lokal). Deshalb besteht die erste Auslieferung aus einem Desktop-Paket. Ein zentraler Produktserver ist im bisherigen Architekturkonzept nicht vorgesehen.

## 2. Geprüfter Stand am 25.10.2026

| Bereich | Tatsächlich geprüft |
| --- | --- |
| Repository | Privat, Eigentümer ist der persönliche Account `WH0999`; GitHub Pro durch Kristian bestätigt |
| Schutz | Branchliste: alle sechs Branches `protected: false`; Ruleset-Liste leer |
| Produktstand | `main` und `frontend`: `2e01cc0`; React, TypeScript, Electron, Vite und npm-Lockfile vorhanden |
| Backendstände | `backend/main`: `22e1f14`; `backend/http`: `286e739`; `backend/profiles`: `e40a628` |
| Organisation | `organisation/resources`: `7cd0bdb` vor dieser Dokumentationsänderung |
| CI | Dateibaum von `main` enthält keine `.github/`-Dateien |
| Tests | Frontend hat kein Testskript; bisherige Backendaufgaben enthalten keinen dokumentierten erfolgreichen CI-Lauf |
| Integration | Rust liegt noch nicht in `main`; Electron-Builder-Konfiguration enthält kein explizites Bundling des Rust-Programms |
| Auslieferung | Builder enthält Vorlagenwerte für Produktname, App-ID und Update-URL; keine fertige Releasekonfiguration |

Geprüft wurden lokale Dokumente und Git-Objekte sowie Repository-Metadaten, Branchliste, Rulesets und Main-Dateibaum über GitHub. Der detaillierte Branch-Protection-Endpunkt war für die Integration nicht zugänglich (HTTP 403); die separate Branchliste meldet den Schutzstatus dennoch ausdrücklich als `false`. Tarifdetails und Actions-Berechtigungen wurden nicht über die Einstellungsoberfläche geprüft.

## 3. Branches und Zuständigkeiten

| Branch                             | Rolle                            | Änderungen                                                                                                                             |
| ---------------------------------- | -------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `main`                             | Integrierter Produktstand        | **Nur über PR**, eine Zustimmung, erfolgreiche CI, aktueller Main-Stand                                                                |
| `backend/main`                     | Dauerhafter Backendbranch        | Direkte Arbeits-Commits und Merges aus `origin/main`; geprüfter PR nach `main`                                                         |
| `frontend`                         | Dauerhafter Frontendbranch       | Direkte Arbeitscommits und Merges aus `origin/main`; geprüfter PR nach `main`                                                          |
| `backend/http`, `backend/profiles` | Bestehende Backend-Arbeitsstände | Vor weiterer Integration Herkunft, Unterschiede und bereits enthaltene Commits prüfen; danach gezielt in `backend/main` zusammenführen |
| `organisation/resources`           | Obsidian-Vault und Aufgaben      | Bewusste direkte Commits; **keine** routinemäßigen Merges mit den Produktbranches                                                      |

`backend/main` ersetzt in den laufenden Arbeitsanweisungen den früheren Namen `backend`. Ein zweiter dauerhafter Backendbranch wird nicht angelegt. Die bestehende Unterbranch-Struktur wird dadurch nicht automatisch zum neuen Standard für jede Aufgabe.

Die beiden dauerhaften Codebranches werden per **Merge Commit** nach `main` integriert und danach weiterverwendet. Squash, Rebase-Merge, lineare Historie und automatisches Löschen nach Merge passen nicht zu diesem Modell. Pro Entwicklungsbranch bleibt höchstens ein unabhängiges Arbeitspaket gleichzeitig im offenen PR.

Workflowdateien, PR-Vorlage, Dependabot-Konfiguration und Buildskripte gehören zum Produktstand auf `main`. Ihre Einführung geht über einen Codebranch und einen geprüften PR. Eine Datei unter `docs/` auf dem Organisationsbranch aktiviert keine Produktpipeline. Den Organisationsbranch dafür **nicht** nach `main` mergen.

## 4. Einführung in drei Stufen

### Stufe 1 – Frontend-CI und Main-Schutz

Zuerst wird `.github/workflows/ci.yml` über `frontend` eingeführt. Ziel ist ein einfacher Ablauf ohne Pfadfilter und ohne vorgetäuschte Backendprüfung.

| Ereignis | Ausführung |
| --- | --- |
| `pull_request` mit Ziel `main` | Gesamten vorgeschlagenen Integrationsstand prüfen, auch bei Änderungen nur an README oder CI |
| `push` nach `main` | Tatsächlich integrierten Stand erneut prüfen |
| `workflow_dispatch` | Optionale manuelle Diagnose, sobald der Workflow im Defaultbranch liegt |

Erster Job: **`Frontend checks`**. Anschließend läuft **`CI gate`**, das den erfolgreichen Abschluss aller in dieser Stufe erforderlichen Jobs verlangt. Nur `CI gate` wird als Pflichtcheck in den Main-Regeln ausgewählt. So bleibt der Name der Mergevoraussetzung bei einer späteren Erweiterung stabil.

Zunächst werden Pflichtjobs ausschließlich über `pull_request` ausgeführt und nach Merge über `push: main`. Zusätzliche Push-Prüfungen auf Entwicklungsbranches sind eine spätere Komfortoption; auf offenen PRs würden sie denselben Stand zusätzlich prüfen.

### Stufe 2 – Backend und Integration verpflichtend prüfen

Vor dem ersten Backend-Merge werden Builddateien und fachfremde Vaultänderungen bereinigt. Derselbe PR erweitert die CI um **`Backend checks`** und die Abhängigkeiten von `CI gate`. Er wird erst nach erfolgreich gelaufenen Frontend- und Backendprüfungen gemergt.

Ab dann gehört der Backendjob in jedem PR nach `main` zum Pflichtumfang. Eine fehlende `backend/Cargo.toml` oder ein fehlendes Lockfile ist ein Fehler. Der Backendjob wird nicht stillschweigend als erfolgreich übersprungen, wenn ein erwartetes Projekt fehlt.

Ein automatischer HTTP-Smoke-Test wird mit der HTTP-Integration ergänzt: Server starten, mit begrenzten Wiederholungen auf Bereitschaft warten, `GET /` auf Port `8081` mit Status und erwarteter Antwort prüfen, Prozess auch im Fehlerfall beenden. Der aktuelle Root-Endpunkt ist ein Basisnachweis, noch kein Nachweis für fachliche `/api/v1`-Funktionen. Weitere Endpunkte erhalten eigene Tests.

### Stufe 3 – Vollständiges Desktop-Paket und Releases

Vorschlag für den ersten unterstützten Auslieferungsumfang: **Windows x64**. Windows-Pakete werden auf einem Windows-Runner gebaut. Weitere Betriebssysteme werden erst mit vereinbartem Testumfang ergänzt.

Vor dieser Stufe müssen Rust-Binary, Electron-Prozesssteuerung und SQLite-Speicherort integriert sein. Erst dann ist ein Paket ein Kandidat für eine vollständige Student-Dashboard-Auslieferung.

## 5. Qualitätsprüfungen

### Frontend checks

Zunächst auf einem GitHub-gehosteten Linux-Runner, ohne produktive Zugangsdaten:

```powershell
npm --prefix frontend ci
npm --prefix frontend run lint
npm --prefix frontend run build
```

`build` ruft bereits `typecheck` für Main/Preload und Renderer auf und baut anschließend mit Electron Vite. Ein zusätzlicher Typecheck-Schritt ist deshalb für denselben Lauf nicht nötig. Der Build ist noch kein Installer und startet die Electron-Oberfläche nicht.

Node ist über `.node-version` auf `24.14.1` festgelegt und wird lokal sowie in CI gleich verwendet. Der ursprüngliche Node-22-Vorschlag wurde bei der Einführung durch die bereits lokal verwendete Node-Version ersetzt. Das npm-Lockfile bleibt versioniert; CI verwendet `npm ci`.

Neue React-Funktionalität erhält passende automatisierte Tests. Ein späteres `test:ci` muss im selben PR samt Testwerkzeug und echten Testfällen eingeführt und an den CI-Job angeschlossen werden. `--if-present` wird nicht als Ersatz für verpflichtende Tests verwendet.

Prettier-Prüfung und strengere Lintwarnungen werden nach einer gezielten Bereinigung der Ausgangsbasis eingeführt. Eine Prüfung formatiert Code nicht automatisch im CI-Runner um.

### Backend checks

Im Backendjob, nach Installation der festgelegten Rust-Toolchain mit `rustfmt` und `clippy`:

```powershell
cargo fmt --manifest-path backend/Cargo.toml --all -- --check
cargo clippy --manifest-path backend/Cargo.toml --locked --all-targets --all-features -- -D warnings
cargo test --manifest-path backend/Cargo.toml --locked --all-targets --all-features
cargo build --manifest-path backend/Cargo.toml --locked
```

Rust `1.99.1` ist in `backend/rust-toolchain.toml` mit `rustfmt` und `clippy` festgelegt. Die CI-Befehle laufen aus `backend/`, damit Rustup diese Toolchain zuverlässig auswählt; die oben angegebenen Manifestpfade zeigen die äquivalenten Cargo-Aufrufe aus dem Repository-Hauptordner, wählen dort für sich allein aber keine Toolchain. `Cargo.lock` bleibt versioniert. Die eingeführte Clippy-Prüfung mit `-D warnings` ist erfolgreich.

Ein erfolgreicher Lauf mit null Tests prüft das Gerüst, aber keine Fachlogik. Neue Handler, Validierung und Speicheroperationen bekommen passende Erfolgs- und Fehlerfälle. Tests verwenden temporäre Datenbanken und simulierte Antworten externer Dienste. Verfügbarkeit von dhbw.app oder Bahn-APIs ist keine Mergevoraussetzung.

### CI gate

Das Gate läuft mit `if: always()` und `needs` auf alle Pflichtjobs. Es vergleicht deren Ergebnisse ausdrücklich mit `success` und beendet sich bei `failure`, `cancelled` oder unerwartetem `skipped` mit Fehler. Ein bloßes erfolgreiches `echo` reicht nicht.

`Frontend checks`, `Backend checks` und `CI gate` erhalten eindeutige Namen. Workflowseitige `paths`-/`paths-ignore`-Filter entfallen für den Pflichtworkflow. Andernfalls können erwartete Checks dauerhaft auf Pending stehen; siehe [GitHubs Hinweise zu Pflichtchecks](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks).

Abgebrochene alte PR-Läufe sind zulässig, wenn ein neuer Commit denselben PR neu prüft. Der neueste relevante Stand muss erfolgreich sein. Ein manueller Diagnoselauf ersetzt den automatisch ausgelösten PR-Lauf nicht.

## 6. Laufzeit, Rechte und Wartung

- CI erhält explizit `permissions: contents: read`; keine produktiven Secrets, keine PR-Freigaben durch den Workflow.
- Checkout persistiert keine Git-Zugangsdaten, wenn spätere Schritte sie nicht benötigen. GitHub-gehostete Runner verwenden.
- Actions werden auf geprüfte vollständige Commit-SHAs festgelegt; Versionskommentare erleichtern spätere Updates. Benötigte fremde Actions werden einzeln zugelassen.
- npm-Cache auf `frontend/package-lock.json` ausrichten. Rust-Cache berücksichtigt Betriebssystem, Toolchain und Lockfile. Caches ersetzen keine Installation oder Tests.
- Vorschlag: 15 Minuten Timeout je normalem Prüfjob, 30 Minuten für Paketbau; Werte nach den ersten realen Läufen anpassen.
- PR-Concurrency fasst nach PR-Nummer zusammen und bricht veraltete Läufe ab. Main- und Releaseprüfungen müssen den tatsächlich auszuliefernden Commit prüfen; Releasejobs werden nicht durch einen neuen PR-Lauf abgebrochen.
- Vorschlag: CI-Artefakte 7 Tage, Releasekandidaten 14 Tage aufbewahren, soweit die Repositoryeinstellung das zulässt. Laufzeiten und Speicherverbrauch nach der Einführungsphase prüfen.
- Dependabot zunächst für npm unter `/frontend` und GitHub Actions unter `/` aktivieren, Cargo unter `/backend` nach Integration ergänzen. Updates bündeln, prüfen und regulär mergen; kein automatischer Merge sicherheitsrelevanter Änderungen.
- Anfänglich Schwachstellenmeldungen über Dependency-/Security-Funktionen prüfen, soweit im Tarif verfügbar. Ein Audit mit externen Datenbanken wird erst nach festgelegtem Umgang mit Funden und vorübergehenden Dienstausfällen zur harten Mergevoraussetzung.

## 7. Paketierung und lokale Laufzeit

Vor dem ersten vollständigen Paket sind folgende Punkte umzusetzen:

1. Rust-Programm für dasselbe Zielsystem und dieselbe Architektur wie Electron bauen.
2. Binary über Electron Builders `extraResources` außerhalb von ASAR beilegen; zur Laufzeit über `process.resourcesPath` finden. Das entspricht der [Builder-Konfiguration für zusätzliche Ressourcen](https://www.electron.build/v26/docs/contents/).
3. Rust aus dem Electron-Main-Prozess starten, auf Bereitschaft warten und Fehler verständlich anzeigen. Doppelte Starts, belegten Port, Prozessabsturz und Beenden der App behandeln. Die API bleibt auf Loopback gebunden.
4. SQLite und veränderliche Nutzerdaten in einem beschreibbaren Benutzerverzeichnis speichern, nicht im Installationsordner. Migrationen versionieren und mit einer bestehenden Datenbank prüfen.
5. Produktname, App-ID, Versionsangaben und Icons bewusst setzen. Die vorhandene Beispiel-Update-URL entfernen; automatische Updates sind zunächst nicht Bestandteil der Auslieferung.
6. Packaging ausdrücklich mit `--publish never` ausführen. Nur der spätere Veröffentlichungsweg darf Artefakte hochladen.
7. Auf einem sauberen Windows-Testsystem ohne installierte Rust-/Node-Entwicklungsumgebung Installation, Start, Backendaufruf, lokale Speicherung, Neustart und Deinstallation prüfen. Nutzerdateien nicht ungefragt löschen.

Ein grüner Typecheck oder ein isolierter Frontend-Installer ersetzt diese Integrationsprüfung nicht. Code Signing wird für eine breitere Verteilung eingeplant. Solange ein internes Testpaket unsigniert ist, wird dies am Kandidaten sichtbar dokumentiert.

## 8. Releaseablauf

Vorschlag: versionierte Kandidaten und bewusste Veröffentlichung statt Veröffentlichung nach jedem Merge.

```mermaid
flowchart LR
    A[Codebranch] --> B[PR nach main]
    B --> C[CI und Review]
    C --> D[Merge Commit]
    D --> E[Main-CI]
    E --> F[Releasekandidat bauen]
    F --> G[Installation gemeinsam pruefen]
    G --> H[GitHub Release bewusst veroeffentlichen]
```

1. Version und Änderungsbeschreibung über einen normalen PR aktualisieren. Electron-Version und Backendversion müssen dem dokumentierten Release zugeordnet sein; sie müssen nicht dieselbe Nummer tragen.
2. Einen Main-Commit mit erfolgreicher Main-CI auswählen. Vollständige Commit-SHA, Version und Prüfnachweise im Vault festhalten.
3. Einen später einzuführenden `workflow_dispatch`-Paketworkflow aus `main` starten. Er prüft seinen Ausführungsref und den gewählten Commit: Commit ist in `main` enthalten, zugehörige CI ist erfolgreich, Releaseversion passt. Ohne diese Prüfungen kein Kandidat. Der Build checkt die ausgewählte SHA aus.
4. Paket für die vereinbarten Plattformen bauen, Prüfsummen und Versionsinformationen erzeugen und als kurzlebige Actions-Artefakte hochladen. Der Paketjob benötigt dafür keine pauschalen Schreibrechte auf Repositoryinhalte.
5. Andere Person prüft das heruntergeladene Paket und dokumentiert Zustimmung, SHA, Workflowlauf und Prüfsumme. Kritische Fehler erzeugen eine Korrektur mit neuem Kandidaten.
6. Tag `vMAJOR.MINOR.PATCH` auf genau den geprüften Commit setzen und einen GitHub-Release mit genau den geprüften Dateien vorbereiten. Beim Übertragen die Prüfsummen erneut vergleichen; zwischen Freigabe und Veröffentlichung nicht neu bauen.
7. Release bewusst veröffentlichen. Zugang zu Dateien des privaten Repositorys bleibt auf berechtigte Personen begrenzt; für eine öffentliche Verteilung ist ein eigener Vertriebsweg festzulegen.

Die Freigabe in Schritt 5 ist zunächst eine dokumentierte Teamregel. Bei privaten Pro-Repositories sind verpflichtende Environment-Reviewer nicht verfügbar; siehe [GitHubs Tarifgrenzen für Environments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments). Der Main-PR unterliegt bereits dem technisch erzwungenen Review. Ein manueller Workflowstart oder ein Releaseentwurf erzwingt für sich allein keine zweite Veröffentlichungsfreigabe.

Später kann ein separater Publishjob nach nachweisbarer Freigabe eingeführt werden; nur dieser erhält `contents: write`. Ein automatischer Tag-Trigger allein weist noch keine Main-Zugehörigkeit, grüne CI oder Releasefreigabe nach. Release-Tags sollen gegen Ändern und Löschen geschützt werden; Namen und Versionen werden nicht nachträglich wiederverwendet.

## 9. Fehlerbehandlung und Rücknahme

- **PR-CI rot:** Ursache beheben, passenden Test ergänzen, erneut pushen und neu prüfen lassen. Flaky Tests oder externe Ausfälle gezielt untersuchen; Pflichtchecks nicht routinemäßig abschalten.
- **Main-CI rot:** Weitere Releases anhalten. Ursache kurzfristig per Korrektur-PR beheben oder den verursachenden Merge mit einem geprüften Revert-PR zurücknehmen. Bei einem Merge-Revert muss der richtige Hauptelternteil gewählt werden.
- **Paket fehlerhaft:** Nicht veröffentlichen; neue Version bzw. neuer Kandidat mit nachvollziehbarem Commit erstellen.
- **Veröffentlichtes Release fehlerhaft:** Betroffene Version sichtbar kennzeichnen, korrigiertes Release bereitstellen und gegebenenfalls die vorherige Anwendungsversion empfehlen. Bei SQLite-Migrationen vorher Datenverträglichkeit prüfen; ein älteres Programm kann nicht automatisch jede neue Datenbank lesen.
- **Prüfung fehlt:** Ergebnis bleibt offen. Ein grüner Build wird nicht als fachlicher oder manueller Abnahmenachweis eingetragen.

## 10. Umsetzung und Abnahme

Die Einführung wird auf dem bestehenden Board geführt:

- [[INT-002 Frontend-CI und PR-Vorlage einführen]]
- [[ORG-001 GitHub-Regeln aktivieren und prüfen]]
- [[INT-003 Backend-CI integrieren]]
- [[INT-004 Desktop-Auslieferung und Releaseablauf umsetzen]]

Pflicht zur ersten Abnahme: Ein absichtlich fehlerhafter PR wird durch CI blockiert; nach Korrektur läuft CI grün, ohne Review bleibt der Merge gesperrt; nach Zustimmung ist er möglich. Ein neuer fachlicher Commit verwirft die frühere Zustimmung. Die dauerhaften Codebranches bleiben nach dem Merge bestehen und lassen sich mit `origin/main` aktualisieren.

Die exakten Workflow-SHAs, Toolchainversionen und Testergebnisse stehen in den Implementierungs-PRs und den Aufgabennachweisen. Bei der ursprünglichen Konzepterstellung wurden keine npm-, Cargo-, Packaging- oder Anwendungstests ausgeführt. Die spätere CI-Abnahme vom 28.10.2026 ist im Umsetzungsstand und in den Aufgaben dokumentiert; Packaging und installierte Anwendung wurden weiterhin nicht geprüft.
