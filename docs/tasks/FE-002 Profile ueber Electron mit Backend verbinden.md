---
projekt: Student Dashboard
typ: Aufgabe
phase: "[[05 Iterativer Entwicklungszyklus]]"
status: Review
verantwortlich:
  - Kristian
prioritaet: Mittel
faellig:
erstellt: 2026-10-30
bereich: Frontend
branch: codex/profile-api-integration
pull_request: https://github.com/WH0999/Student-Dashboard/pull/13
tags:
  - aufgabe
  - api
---

# FE-002 Profile ueber Electron mit Backend verbinden

## Beschreibung

Ersten durchgängigen Lesezugriff von React über Preload und Electron Main auf die vorhandene Rust-API umsetzen. Vorhandene Profile laden und ein Profil für die anschließende Stundenplan-Anbindung auswählen. API-Vertrag: [[Student Dashboard HTTP API]].

## Fertig, wenn

- [x] `GET /profiles` wird über eine feste Main-/Preload-Brücke aufgerufen; der Renderer erhält keine frei wählbare HTTP-Methode oder Zieladresse.
- [x] Profilmodell, IPC-Antwort und `window.api` sind typisiert; Antworten werden zur Laufzeit geprüft.
- [x] Ladezustand, leere Profilliste, Fehler und erneutes Laden sind erkennbar.
- [x] Ein Profil lässt sich auswählen; die Auswahl liegt im Dashboard-State.
- [x] Typechecks, Build und passende Tests sind erfolgreich dokumentiert.
- [x] Erfolgreicher Abruf, leere Antwort und Backend-Ausfall sind über die Electron-Brücke geprüft.
- [ ] Code-PR, Prüfung durch die andere Person und Merge nach `main` sind dokumentiert.

## Unteraufgaben

- [x] Gemeinsame Typen und Profil-HTTP-Client anlegen.
- [x] IPC-Handler und schmale Preload-API ergänzen.
- [x] Profilauswahl in das Dashboard einbinden.
- [x] Fehlerfälle und Laufzeitverhalten prüfen.
- [x] Prüfergebnisse und nächsten Schritt festhalten.

## Notizen

- 30.10.2026: Umsetzung im Frontend-Worktree begonnen. Die Pflege dieser Aufgabe ist vom Nutzer beauftragt; Verantwortlichkeit wie bei der vorhandenen Frontend-Setupaufgabe Kristian zugeordnet.
- Verbindungsentscheidung für diesen Durchlauf: React → Preload → Electron Main → `http://127.0.0.1:8081/profiles`. Dadurch ist keine CORS-Änderung am Backend erforderlich.
- Umfang dieses Schrittes: Profile lesen und auswählen. Profilerstellung, Tagesplan, echte Statusberechnung und automatischer Backendstart folgen separat.
- Bestehende Änderungen an Obsidian-Einstellungen und die unversionierte Phasendokumente-Patchdatei werden nicht bearbeitet.
- Vor der unten dokumentierten Unterbrechung stand die Aufgabe auf `In Arbeit`. Lokale Prüfungen ersetzen weder Veröffentlichung noch Review oder Merge.
- 30.10.2026: Veröffentlichungsschritt vorübergehend zurückgestellt, um [[Frontend-Entwicklungsumgebung prüfen]] einschließlich des gemeldeten `npm ci`-Fehlers abzuschließen. Die Umsetzung ist lokal abgeschlossen und committed; die Karte wird während dieser Unterbrechung gemäß WIP-Regel im Backlog geführt.
- 30.10.2026: Nutzer hat den lokalen Funktionstest nach Start von Backend und Electron bestätigt.
- 30.10.2026: Auf Nutzerwunsch einen Feature-Branch `codex/profile-api-integration` vom Frontend-Stand `c161127` erstellt. Ziel für eine spätere Übernahme ist `frontend`; noch kein Merge erfolgt.

## KI-Unterstützung

Implementierung der Profil-API-Brücke, Profilauswahl, Tests und zugehörige Dokumentation wurden mit OpenAI Codex erstellt. Die vorbereitenden Lint-Korrekturen stammen ebenfalls von Codex. Alle neuen Commits tragen den Trailer `AI-Assisted-By: OpenAI Codex`. Automatisierte Prüfungen und der vom Nutzer bestätigte lokale Funktionstest sind unten dokumentiert; ein Review durch die andere Person steht weiterhin aus.

## Lokale Code-Commits

| Commit | Inhalt |
| --- | --- |
| `6f444b5` | Explizite JSX-Rückgabetypen und Formatierung der bisherigen Dashboard-Components |
| `168d77e` | Typisierte Profil-API-Brücke über Main und Preload |
| `8fce14e` | Profilauswahl mit Lade-, Leer- und Fehlerzuständen im Dashboard |
| `e4ac376` | HTTP-Clienttests, Electron-Integrationstest und Nutzungsdokumentation |

## Prüfergebnisse

Prüfstand 30.10.2026, lokal im Frontend-Worktree:

- `npm run build`: erfolgreich, einschließlich Main-/Preload- und Renderer-Typechecks.
- `npm run lint`: erfolgreich, ohne Fehler und Warnungen. Die vier bisherigen Karten haben die von ESLint geforderten expliziten Rückgabetypen erhalten; vorhandene Formatabweichungen in den betroffenen TSX-Dateien wurden vereinheitlicht.
- `npm test`: 14 erfolgreiche HTTP-Clienttests. Geprüft: normale und leere Antworten, fester Endpunkt, deaktivierte Redirects, HTTP-Fehler mit leerem Body, Verbindungsfehler, Timeout beim Abruf und Lesen, falscher Content-Type, ungültiges JSON und fehlerhafte Profildaten einschließlich unsicherer numerischer IDs.
- `npm run test:electron`: erfolgreicher Durchlauf mit gebauter Electron-Anwendung und tatsächlicher Rust-Binary aus dem Backend-Worktree. Eigene temporäre SQLite-Datenbank, zwei ausschließlich dort angelegte Testprofile. Leere Liste, Laden/Rendern/Auswahl, Fehler nach Beenden des Testbackends und Ablehnung eines IPC-Aufrufs nach Navigation zu `about:blank` geprüft. Testbackend und Testdaten werden anschließend entfernt; bestehende Profildaten bleiben unberührt.
- Die Testinstanz von Electron bleibt unsichtbar; keine installierte Anwendung oder Releasepaket geprüft. CI-Ausführung der neuen Tests ist noch nicht eingerichtet.

## Nächster Schritt

Die ausgewählte Profil-ID an die Stundenplan-Kachel weitergeben und `GET /profiles/{id}/schedule/day?date=YYYY-MM-DD` über denselben Verbindungsweg ergänzen. Lade-, Leer- und Fehlerzustände separat behandeln. Die Statusanzeige verwendet später unabhängig vom in der Kachel gewählten Datum den aktuellen Stundenplan und die Uhrzeit.

## Offene Punkte

- Auswahl ist bislang nur im Dashboard-State gespeichert. Erneutes Laden setzt die Auswahl zurück; nach App-Neustart wird erneut ausgewählt.
- Profilanlage ist noch nicht in der Oberfläche umgesetzt.
- Statusleiste, Datum und Wetter verwenden weiterhin Beispieldaten.
- [PR #13](https://github.com/WH0999/Student-Dashboard/pull/13) wurde nach `frontend` gemergt. Eine Übernahme nach `main` und die dokumentierte Abnahme durch die andere Person sind damit noch nicht nachgewiesen; die Karte bleibt auf `Review`.

## Veröffentlichter PR

Prüfstand 30.10.2026: PR #13 ist offen, kein Draft und noch nicht gemergt. Head ist `codex/profile-api-integration` bei `e4ac376`; Ziel ist `frontend`.

Der Nutzer hat die drei UI-Commits inzwischen nach `frontend` gepusht. Der direkte GitHub-Branchvergleich und `git ls-remote` bestätigen `frontend` bei `c161127` und den Feature-Branch bei `e4ac376`: vier zusätzliche Commits, 20 geänderte Dateien und keine Rückstände gegenüber dem Zielbranch.

Der bestehende PR #13 zeigte zunächst weiterhin sieben Commits und 24 Dateien bei Base-SHA `b11b312`. Die frühere Einschätzung, der vorgesehene PR-Umfang sei durch den Push bereits hergestellt, war falsch. GitHub hält bei bestehenden PRs den Base-Commit von der Erstellung fest; ein aktueller Branchvergleich kann deshalb vom PR-Diff abweichen. Dieses Verhalten ist in den GitHub Docs unter "Changing the base branch of a pull request" und "Differences between commits on compare and pull request pages" beschrieben.

Der Nutzer hat die Base über die PR-Bearbeitung vorübergehend gewechselt und anschließend wieder auf `frontend` gesetzt. Die erneute GitHub-Abfrage am 30.10.2026 bestätigt jetzt auch für den PR selbst Base-SHA `c161127`, Head-SHA `e4ac376`, vier Commits und 20 geänderte Dateien. Der PR ist offen, kein Draft und laut GitHub konfliktfrei mergebar; ein Merge ist noch nicht erfolgt. Der vorgesehene PR-Umfang ist damit bestätigt. Nächster Schritt ist das Review durch die andere Person.

Die PR-URL wurde im Board und als Anhang des Codex-Chats hinterlegt. Diese Umfangskontrolle ersetzt kein Code-Review und keine Zustimmung der anderen Person.

## Übernahme nach frontend

30.10.2026: Nutzer hat den Merge selbst durchgeführt. GitHub bestätigt PR #13 als gemergt mit Merge-Commit `dc95b06dc1dcadc600ff7608855c1999f4fc3089`. Der Frontend-Worktree steht auf `frontend` bei diesem Commit und ist mit `origin/frontend` synchron; der Codeworktree ist sauber. Es wird keine Übernahme nach `main` oder zusätzliche Reviewerzustimmung behauptet.

Der nächste Entwicklungsschritt ist in [[FE-007 Tagesstundenplan fuer ausgewaehltes Profil anzeigen]] erfasst. Zunächst wird ausschließlich das gemeinsame TypeScript-Modell `Lecture` anhand des vorhandenen API-Vertrags angelegt.
