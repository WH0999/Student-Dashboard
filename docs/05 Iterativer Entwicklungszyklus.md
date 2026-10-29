---
projekt: Student Dashboard
typ: Phase
phase: Iterativer Entwicklungszyklus
reihenfolge: 5
status: Entwurf
verantwortlich: []
erstellt: 2026-10-23
tags:
  - projektverwaltung
  - entwicklung
---

# Iterativer Entwicklungszyklus

Dieser Ablauf wird für jede fachlich zusammenhängende Aufgabe wiederholt. **Prüfstand: 29.10.2026**, Produktcode `main` = `b11b312`. Vorhandene Prüfungen und geplante Erweiterungen sind getrennt beschrieben. Die verbindlichen Aufgabenstatus und Abschlusskriterien stehen in [[Zusammenarbeit mit Git und Obsidian - Konzept#5. Status und Definition of Done]], Werkzeuge und Befehle in [[04 Entwicklungssetup]].

## A – Feature auswählen & Akzeptanzkriterien prüfen

### Priorisierte Story wählen

1. Organisationsworktree und zuständigen Codeworktree aktualisieren; vorher Git-Status prüfen und lokale Änderungen erhalten.
2. In [[Todos.base]] eine eigene Aufgabe aus `Bereit` wählen. Must-Funktionen F1–F5 aus [[02 Problemstellung]] und ihre technischen Abhängigkeiten gehen optionalen Erweiterungen vor. Fehlende Arbeitspakete vor Beginn als Aufgaben unter `docs/tasks/` erfassen.
3. Ziel, Abnahmekriterien, Bereich, Branch, Priorität und genau eine verantwortliche Person prüfen. Pro Person höchstens eine Aufgabe gleichzeitig bearbeiten. Während eines offenen PRs auf einem dauerhaften Codebranch keine unabhängige Folgeaufgabe dort beginnen.
4. Aufgabe auf `In Arbeit` setzen und bewusst über Git teilen. Blockaden mit Ursache und nächstem Schritt dokumentieren; die Statusregeln des Zusammenarbeitskonzepts anwenden.

### Anforderungen gegen Akzeptanzkriterien prüfen

Vor der Umsetzung festhalten: Welche Anforderung wird erfüllt, welche Eingaben sind nötig, welches Ergebnis ist sichtbar und wie wird es geprüft? Mindestens Hauptfall, Leerzustand, ungültige Eingabe und relevanten Fehlerfall berücksichtigen. Bei Speicherung zusätzlich Neustart, Profilzuordnung und Datenverlust prüfen.

Beispiel F3: Eine Notiz wird für das ausgewählte Profil/Fach gespeichert, nach erneutem Öffnen unverändert angezeigt und bei einem Speicherfehler im Editor erhalten. Vorhandener Backend-Roundtrip allein erfüllt die gesamte UI-Abnahme noch nicht. API-Vertrag, betroffene Migrationen und Abhängigkeiten vor parallelen Backend-/Frontendarbeiten abstimmen; offene Entscheidungen bleiben sichtbar, statt durch Implementierung stillschweigend festgelegt zu werden.

## B – Implementieren

### Frontend, Backend und Datenbank integrieren

Im zuständigen Codeworktree arbeiten: Rust auf `backend/main`, React/Electron auf `frontend`; Aufgaben und Fachentscheidungen bleiben auf `organisation/resources`. Gemeinsame Änderungen werden über geprüfte PRs und `main` ausgetauscht. Schnittstellenreferenz: [[Student Dashboard HTTP API]], Architektur: [[03 Lösungskonzept]].

Für ein durchgängiges Feature Backend-, Frontend- und Integrationsarbeit mit gegenseitigen Aufgabenlinks aufteilen. Vereinbarte Beispieldaten ermöglichen parallele UI-Arbeit, ersetzen aber nicht den Test gegen das echte Backend. Der Verbindungsweg zwischen Renderer und lokaler API ist noch offen; ihn vor der abhängigen Integration entscheiden und dokumentieren. Bei Profilwechseln abhängige Daten zurücksetzen und verspätete Antworten dem richtigen Profil zuordnen.

### Kernfeatures sauber umsetzen

Kleine nutzbare Abläufe fertigstellen, beispielsweise Profil → Fächer → Notiz speichern/erneut laden. Vorhandene Profil-, Stundenplan-, Fach-, Link- und Notizhandler erweitern, statt den früheren `/api/v1`-Entwurf parallel einzuführen. Aufgaben und Bahn-Anbindung fehlen bislang und benötigen abgestimmte Verträge. Fachliche Kacheln sollen unabhängig laden; Lade-, Leer-, Speicher- und Fehlerzustände gehören zum jeweiligen Feature.

### Technische Schulden gering halten

Keine ungenutzten Abstraktionen oder fachfremden Umbauten im Feature-PR. Bekannte Lücken mit Auswirkung, nächstem Schritt und Verantwortlichkeit in einer Aufgabe erfassen; eine noch nicht zugewiesene Folgearbeit ausdrücklich als offen belassen. Aktuelle Risiken sind unter anderem fehlende Frontendtests, uneinheitliche Fehlerantworten, fehlende Rapla-Zeitbegrenzung/Fallback und offene Electron-Härtung. Sicherheits- oder Datenverlustprobleme vor einer Veröffentlichung beheben; andere Einschränkungen nachvollziehbar priorisieren.

## C – Codequalität & Sicherheit absichern

### Clean Code & SOLID

Die konkreten [[04 Entwicklungssetup#Coding Guidelines festlegen|Coding Guidelines]] anwenden. Kleine Funktionen, aussagekräftige Namen und klare Modulverantwortung prüfen. HTTP-Details aus Darstellung und Fachlogik heraushalten; gemeinsame Logik nur bei tatsächlicher Wiederholung auslagern. SOLID dient als Prüffrage zur Änderbarkeit, nicht als Vorgabe, jede Funktion mit zusätzlichen Interfaces zu umgeben.

### Sinnvolle Design Patterns

Vorhandene Trennung begründet fortführen: Rapla-Client als Adapter zur externen Datenquelle, Axum-State für gemeinsam benötigte Abhängigkeiten und Fachmodelle mit Speicheroperationen für lokale Daten. Ein separates Repository-Interface oder komplexe zusätzliche Schichten sind bislang nicht vorhanden und werden nur bei begründetem Bedarf eingeführt. Die Benennung eines Patterns ist kein Qualitätsnachweis; die Änderung muss eine konkrete Kopplung oder Wiederholung lösen.

### Dependency Injection

Handler erhalten `Arc<AppState>` über Axum; `AppState::from_database` erlaubt Tests mit einem isolierten SQLite-Pool. Der konkrete Rapla-Client ist noch nicht austauschbar injizierbar. Für kontrollierte erfolgreiche und fehlerhafte Anbieterantworten ist eine passende Testnaht noch zu ergänzen. Ein DI-Framework ist für diesen Umfang nicht erforderlich.

### Code Reviews / Pull Requests

Für `main` sind eine Zustimmung durch die andere Person, gelöste Reviewdiskussionen, aktueller Main-Stand und `CI gate` technisch verpflichtend. Neue Commits verwerfen Zustimmungen. Die vorhandene PR-Vorlage verlangt Aufgabenlink, Verhalten, tatsächliche Prüfungen und Einschränkungen. Reviewer prüft Kriterien, Verständlichkeit, Fehlerbehandlung, Datenzugriffe und Tests. Einrichtung und Nachweise: [[GitHub - Branch Rules und CI-CD Walkthrough]], [[ORG-001 GitHub-Regeln aktivieren und prüfen]].

### Logging & Fehlerbehandlung

Erwartbare Fehler zurückgeben, nicht durch Panik beenden. Nutzer sehen eine verständliche Meldung und einen passenden nächsten Schritt; eingegebene Texte bleiben bei fehlgeschlagener Speicherung erhalten. Diagnoselogs nennen Vorgang und Fehlerart, enthalten aber keine vollständigen Notizinhalte oder Zugangsdaten. Datenbankdetails gehören nicht in Clientantworten.

Vorhanden sind Konsolenausgaben und strukturierte Profilfehler; ein einheitliches Logging-/Fehlerkonzept für alle Handler ist noch nicht umgesetzt. Bei neuen Handlern den Vertrag dokumentieren und im Frontend JSON-, Text- und leere Fehlerantworten behandeln. Eine Zeitüberschreitung oder ein `502` darf nicht als erfolgreicher leerer Stundenplan erscheinen.

### Input-Validierung

Frontendvalidierung erklärt Fehler früh; das Backend prüft unabhängig davon. Vorhanden sind unter anderem Pflichtfeldprüfung bei Profilen, Datums- und ID-Parsing, Kurszugehörigkeitsprüfung, Linkgrenzen und Notizgrößenlimit. SQL-Abfragen binden Werte als Parameter; Fremdschlüssel sichern Beziehungen.

Die vorhandene Linkprüfung akzeptiert nur bestimmte Präfixe und ersetzt keinen vollständigen URL-Parser. Vor dem Öffnen im Browser Schema und Ziel prüfen, insbesondere `javascript:` und `file:` ablehnen. Notiz-Markdown bleibt im Backend Text; ein künftiger Renderer muss gefährliches HTML vermeiden bzw. bereinigen. Grenzen zählen teilweise UTF-8-Bytes; passende Mehrbyte- und Grenzfälle testen. Fehlende Grenzen oder Validierung werden nicht aus dem bloßen Einsatz von TypeScript oder Rust als erfüllt abgeleitet.

### Authentifizierung

**Ist-Stand:** Die lokale API hat keinen Login, kein Token und keine Session; sie bindet an `127.0.0.1:8081`. Für die vorgesehene persönliche Desktopnutzung ist ein zentraler Benutzerkontendienst bisher nicht vorgesehen. Ein Login würde zusätzliche Konten, Passwortspeicherung und Betrieb erfordern, ohne allein den Zugriff auf lokale Dateien zu lösen.

**Noch abzustimmen:** Ob die lokale API zusätzlich gegen fremde lokale Aufrufer abgesichert wird, beispielsweise durch ein bei jedem Start erzeugtes Geheimnis im kontrollierten Electron-/Backend-Verbindungsweg. Loopback begrenzt Netzwerkzugriffe, schützt aber nicht vor anderen Prozessen auf demselben Rechner. CORS ist kein Ersatz für Authentifizierung. Die Entscheidung hängt vom noch offenen Verbindungsweg aus [[03 Lösungskonzept]] ab und muss vor Auslieferung samt Testfällen festgehalten werden. Ein späterer zentraler oder gemeinsam genutzter Betrieb benötigt ein neues Authentifizierungs- und Berechtigungskonzept.

### Rollen & Berechtigungen

Produktseitig gibt es bislang keine Administrator-/Benutzerrollen. Lokale Profile wählen Kurs und persönliche Daten; ihre IDs sind keine Identitätsnachweise. Die Handler filtern Links und Notizen nach Profil und prüfen den Fachkurs, aber ein API-Aufrufer kann grundsätzlich eine andere Profil-ID angeben. Diese Datenzuordnung ist für die Organisation lokaler Einträge sinnvoll, darf jedoch nicht als Zugriffsschutz zwischen Personen beschrieben werden.

Für die aktuelle lokale Nutzung sind zusätzliche Produktrollen nicht aus den Anforderungen begründet. Betriebssystemkonto und Dateiberechtigungen bilden eine lokale Schutzgrenze; SQLite ist dadurch nicht anwendungsseitig verschlüsselt. Entwicklungsrollen sind davon getrennt: eine verantwortliche Person pro Aufgabe und Review durch die andere Person.

### Dependency-/Vulnerability-Check

Lockfiles erhalten und Updates bewusst prüfen. Dependabot ist für npm, Cargo und GitHub Actions eingerichtet; Versionsvorschläge sind noch kein Nachweis der Schwachstellenfreiheit. Die CI verwendet minimale Inhaltsleserechte und per Commit fixierte Actions.

Ein verpflichtender Security-Scan ist aktuell nicht eingerichtet. Als Ergänzung sind passende npm-/Cargo-Sicherheitsprüfungen samt Auswertung und Umgang mit Findings zu wählen und einzubinden; keine erfolgreiche Prüfung behaupten, bevor Werkzeug und Lauf nachgewiesen sind. Vor Auslieferung Electron-Konfiguration, Preload/IPC, externe Links und Markdown prüfen. `sandbox: false` und unkontrollierte externe URLs im aktuellen Gerüst bleiben konkrete offene Härtungspunkte.

## D – Testen

Die folgenden Angaben unterscheiden geprüften Bestand und erforderliche Ergänzungen. Ein grüner Build bestätigt keine vollständige Funktionalität oder Testabdeckung.

### Unit-Tests

Vorhanden sind Rust-Tests für Profil-/Kursnormalisierung und Stundenplanlogik: Tagesfilter, Sortierung, ISO-Wochen über Jahresgrenzen und optionale Veranstaltungsmetadaten. Für geänderte Fachlogik passende Normal-, Leer- und Grenzfälle ergänzen. Tests sollen das fachliche Verhalten prüfen und nachvollziehbare Daten verwenden.

### Integrationstests

Vorhandene API-Tests senden Anfragen über Tower an den echten Axum-Router; Speichertests verwenden isolierte In-Memory-Datenbanken mit Produktmigrationen. Geprüft werden unter anderem Profilvalidierung/-persistenz, Link- und Notizoperationen, Profilzuordnung, Fachsynchronisation, Fremdschlüssel und Kaskaden. Der separate HTTP-Smoke-Test startet die gebaute Binary mit temporärer Dateidatenbank und prüft `GET /`.

Noch fehlen ein fachlicher Test der angebundenen Electron-Oberfläche, kontrollierte erfolgreiche Rapla-Handlerantworten und eine dokumentierte Neustartprüfung der vollständigen App. API- und Speichertests nicht mit diesen Nachweisen gleichsetzen.

### Frontend-/Komponententests

Noch nicht eingerichtet: `frontend/package.json` enthält kein Testskript und kein entsprechendes Testwerkzeug. Lint, Typecheck und Build laufen bereits. Mit neuer React-Fachfunktion Testwerkzeug und echte Tests im selben PR einführen und an die CI anschließen; Frameworkwahl bleibt offen. Relevante Fälle sind Laden/Leerzustand/Fehler, Profilwechsel, Eingabeprüfung und Erhalt nicht gespeicherter Notizen. Tastaturbedienung zusätzlich am realen UI prüfen.

### E2E-Tests

Noch nicht vorhanden. Ein künftiger Durchlauf soll Profilwahl, Stundenplan, Link/Notiz, Aufgaben und Rückweg am vollständigen Produkt prüfen, mit kontrollierten externen Daten. Für die Auslieferung kommen Installation, Backendbereitschaft, Speicherung, Neustart und Deinstallation auf einem sauberen Zielsystem hinzu; INT-004 enthält die Abnahme. Bis zur Automatisierung sind tatsächlich ausgeführte manuelle Abläufe mit Version, Schritten, Soll-/Ist-Ergebnis und Einschränkungen zu protokollieren.

### Negativtests

Vorhandene Backendfälle prüfen unter anderem ungültige Eingaben, fehlende Ressourcen, falschen Fachkurs, unerlaubtes Linkpräfix und zu große Notizen. Die früheren absichtlichen Frontend- und Backendfehler haben das blockierende Gate nachgewiesen und wurden wieder entfernt; Nachweise in INT-002/INT-003 und ORG-001. Für neue Funktionen zusätzlich Netzwerk-/Speicherfehler, abgebrochene Anfragen und fehlgeschlagene Wiederholungen prüfen. Ein nicht erreichbarer externer Live-Dienst darf die Tests nicht zufällig rot machen.

### Grenzwerttests

Vorhanden sind beispielsweise ISO-Wochen am Jahreswechsel, leere Fachnamen und eine Notiz oberhalb des Limits. Für geänderte Grenzen jeweils darunter, genau am Limit und darüber testen; dabei UTF-8-Bytes beachten. Zusätzlich Zeitzonen-/Tageswechsel, überfällige Aufgaben, fehlende optionale Angaben und doppelte Synchronisation berücksichtigen. Diese vollständige Fallmenge ist noch nicht als getestet nachgewiesen.

### Sicherheitstests

Bestehende Tests betreffen unter anderem gebundene SQL-Werte, Fremdschlüssel, Profilfilter und abgewiesene Linkpräfixe. Noch zu prüfen sind vollständige URL-Behandlung, gefährlicher Markdown-Inhalt, IPC-Eingaben, unerwünschte lokale API-Aufrufe und Electron-Härtung. Authentifizierungs-/Verbindungsentscheidung bestimmt die genauen Tests. Ein bestandener Clippy-Lauf ist kein Sicherheitstest dieser Abläufe.

### Testabdeckung messen

Eine Coverage-Messung ist bisher nicht eingerichtet; aus 26 Tests wird keine Prozentangabe abgeleitet. Zunächst Anforderungen und Fehlerfälle mit nachvollziehbaren Tests verknüpfen. Werkzeug, Messumfang und gegebenenfalls Zielwert für Rust und Frontend erst gemeinsam festlegen; keine unbegründete 100-%-Zusage. Nicht abgedeckte kritische Abläufe bleiben in Aufgabe und PR sichtbar.

### CI-Pipeline laufen lassen

Die CI ist bereits eingerichtet: `Frontend checks` prüft Installation, Lint, beide Typechecks und Build; `Backend checks` Formatierung, Clippy, Tests, Build und HTTP-Start. `CI gate` verlangt beide Jobs erfolgreich. Lokale Befehle und Aufrufverzeichnisse stehen in [[04 Entwicklungssetup]], Details in [[CI-CD - Konzept#5. Qualitätsprüfungen]].

Prüfstand des erfolgreichen [Main-Laufs zu `b11b312`](https://github.com/WH0999/Student-Dashboard/actions/runs/40757029891): 26 Backendtests und HTTP-Smoke-Test erfolgreich. Diese historischen Ergebnisse ersetzen keinen Lauf für einen neuen Code-PR. Nach Änderungen neu prüfen und tatsächliche Ergebnisse, Actions-Link, manuelle Prüfungen und ausgelassene Checks im PR eintragen. Reine Dokumentationsänderungen werden auf Inhalt, Konsistenz und Links geprüft; dafür keine ungeprüften Codeergebnisse behaupten.

## E – Dokumentation aktualisieren

### README & Setup

Bei geänderten Installations-, Start- oder Prüfbefehlen die Produkt-README im zuständigen Codebranch anpassen. Die historische README des Organisationsbranches nicht als zweite Produktanleitung pflegen. Die Phasen und Detailkonzepte im Vault verlinken; Werkzeugdetails in [[04 Entwicklungssetup]] aktuell halten.

### Architektur / ADRs

Änderungen mit Kontext, erwogenen Optionen, Entscheidung und Folgen in [[03 Lösungskonzept]] oder einer dort verlinkten Entscheidungsnotiz festhalten. Umgesetzt, geplant und offen unterscheiden. Entscheidungen zu Verbindungsweg, lokaler API-Absicherung, Bahn-Anbieter und Auslieferungsplattform nicht aus einer Beispieldatei ableiten.

### API-Doku

[[Student Dashboard HTTP API]] zusammen mit Methoden, Pfaden, Request-/Responsefeldern, Statuscodes und Beispielen nachführen. Migrationen und Datenmodell abgleichen. Keine neuen `/api/v1`-Pfade als vorhanden beschreiben; aktuelle Basis ist `http://127.0.0.1:8081` ohne Präfix.

### Benutzerdoku

Pro nutzbarem Ablauf kurze Bedienung, nötige Voraussetzungen, Speicherverhalten und Fehlerbehebung beschreiben. Vor Veröffentlichung Installation, persönlichen Datenpfad, Sicherung, bekannte Einschränkungen und Deinstallation ergänzen. Dokumentation muss dem tatsächlich bedienbaren Stand entsprechen.

### Testfälle & Ergebnisse

In der Aufgabe Kriterien und zugehörige Tests bzw. manuelle Schritte verknüpfen. Datum, geprüften Commit/Version, ausgeführte Befehle, Ergebnis und Grenzen festhalten. Erfolgreiche CI verlinken; geplante oder nicht ausgeführte Tests ausdrücklich so bezeichnen. Fehlgeschlagene Fälle mit Behebung und erneutem Ergebnis dokumentieren.

### Bekannte Einschränkungen

Offene Fehler, Risiken und nicht implementierte Funktionen in Aufgabe und PR nennen. Beispielsweise weist eine vorhandene Notiz-API noch keine funktionierende Notizoberfläche nach; ein Frontend-Installer enthält noch nicht automatisch die Rust-API. Einschränkungen mit konkreter Folgearbeit verbinden.

### Beispiele / Screenshots

Beispiele anhand des aktuellen Vertrags prüfen und Beispieldaten kennzeichnen. Screenshots nur vom tatsächlich vorhandenen UI verwenden; Wireframes als Planung beschriften. Keine persönlichen Einträge oder Zugangsdaten abbilden. Obsidian-Verlinkungen und verknüpfte Überschriften nach Änderungen prüfen.

## F – Review / Merge

### PR prüfen

Nach lokalen Prüfungen Codebranch pushen, PR nach `main` mit der vorhandenen Vorlage öffnen, Aufgabenlink und Nachweise ergänzen und Aufgabe auf `Review` setzen. Die andere Person prüft Diff und Abnahmekriterien, relevante Tests, Sicherheit, Datenmodell und Dokumentation. Ein grünes Gate ersetzt diese fachliche Prüfung nicht. Bei reinen Organisationsaufgaben den veröffentlichten Vaultstand statt eines Code-PRs prüfen.

### Qualitätsmängel beheben

Reviewerhinweise bearbeiten und Diskussionen nach nachvollziehbarer Klärung lösen. Weitere Codecommits auf denselben Branch bringen; betroffene lokale Prüfungen und PR-CI wiederholen und erneute Zustimmung abwarten. Bei fachlicher Scope-Änderung Kriterien und PR-Beschreibung anpassen. Keine Pflichtprüfung abschalten, um einen Fehler zu umgehen.

### In Main integrieren

Nach erfüllten Kriterien, erfolgreicher CI, aktuellem Basisstand und Zustimmung führt der PR-Autor den Merge Commit aus. Main-CI kontrollieren; bei Fehlern Ursache untersuchen und regulär korrigieren bzw. bei Bedarf per Revert-PR zurücknehmen. Keine veröffentlichte Historie überschreiben.

Dauerhafte Branches `frontend` und `backend/main` weiterverwenden und spätestens vor der nächsten Aufgabe aus `origin/main` aktualisieren. Erst mit Reviewnachweis und erforderlichem Merge die Aufgabe im Vault auf `Erledigt` setzen und teilen. Größere Dokumentationsänderungen benötigen ebenfalls die Prüfung der anderen Person. Ein Release setzt zusätzlich einen geprüften vollständigen Desktop-Kandidaten gemäß [[INT-004 Desktop-Auslieferung und Releaseablauf umsetzen]] voraus.
