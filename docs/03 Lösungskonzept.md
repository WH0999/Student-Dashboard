---
projekt: Student Dashboard
typ: Phase
phase: Lösungskonzept
reihenfolge: 3
status: Entwurf
verantwortlich:
  - Kristian
erstellt: 2026-10-23
tags:
  - projektverwaltung
  - loesungskonzept
---

# Lösungskonzept

**Prüfstand: 29.10.2026.** Der Implementierungsabgleich bezieht sich auf `main` = `b11b312`; `backend/main` und `frontend` enthalten denselben Stand. Geplante Funktionen und Auslieferungsschritte sind unten ausdrücklich gekennzeichnet. Der historische Code auf `organisation/resources` wird nicht als aktueller Produktstand verwendet.

## Tech-Stack wählen

Der vorhandene Produktcode verwendet:

- **Frontend:** React und TypeScript in Electron, gebaut mit Electron Vite. Die Oberfläche ist bisher ein Zählergerüst.
- **Backend:** Lokal laufende Rust-API mit Axum und Tokio; externe HTTP-Abfragen über Reqwest.
- **Datenbank:** SQLite über SQLx mit versionierten Migrationen.
- **Externe Datenquellen:** Implementiert ist der Rapla-Abruf über `https://api.dhbw.app/rapla`. Eine Bahn-API ist noch auszuwählen und anzubinden; Wetter bleibt eine optionale Erweiterung.

Entwicklungswerkzeuge, festgelegte Node-/Rust-Versionen und lokale Befehle stehen in [[04 Entwicklungssetup]].

## Architektur & Komponenten planen

Ziel ist eine lokale Desktop-Anwendung: React stellt die Informationen dar, Electron stellt die Desktop-Laufzeit bereit und die Rust-API bündelt externe Abfragen sowie lokale Speicherung. Das vermeidet einen eigenen zentralen Produktserver und hält persönliche Einträge auf dem Rechner. Aktuelle externe Informationen benötigen weiterhin Internetzugriff.

```mermaid
flowchart LR
    Frontend[React in Electron: Gerüst] -. geplante Anbindung .-> Backend[Rust / Axum auf 127.0.0.1:8081]
    Backend <--> SQLite[Lokale SQLite-Datenbank]
    Backend --> Stundenplan[dhbw.app / Rapla]
    Backend -. noch offen .-> Bahn[Bahn-API]
```

- **Frontend:** Darstellung der Daten, Benutzereingaben sowie Lade- und Fehlermeldungen.
- **Rust-API:** Vorhandene Handler unter `http/routes` prüfen Anfragen; die Module `profile`, `subjects` und `lectures` enthalten Fachlogik und Datenmodelle. Profilfehler haben bereits ein strukturiertes JSON-Format, andere Handler noch nicht durchgehend.
- **API-Anbindungen:** Je externer Datenquelle eine getrennte Komponente, damit Änderungen an einem Anbieter gezielt angepasst werden können.
- **Lokale Datenhaltung:** Profile, Fächer, Links und Notizen sind vorhanden. Aufgaben und weitere Einstellungen aus [[02 Problemstellung]] müssen noch ergänzt werden.

`AppState` hält SQLite-Pool und Rapla-Client und wird über Axum-State an die Handler übergeben. Die Trennung ermöglicht Tests mit isolierter Datenbank. Der Rapla-Client ist bislang konkret eingebunden; erfolgreiche Anbieterantworten sind noch nicht über einen austauschbaren Testclient integriert geprüft.

**Offene Integrationsentscheidung:** Die API hat keine CORS-Middleware; direkte Renderer-Abfragen über einen anderen Origin funktionieren daher nicht ohne weitere Einrichtung. Mögliche Lösungen sind eine kleine typisierte Main-/Preload-Brücke für die lokalen HTTP-Aufrufe oder eine gezielte CORS-/Proxy-Konfiguration. Der Verbindungsweg bleibt nach der Abstimmung ausdrücklich offen; die Grafik beschreibt kein bereits angebundenes Frontend. Eine pauschale Freigabe beliebiger Origins oder das Abschalten der Electron-Websicherheit ist nicht vorgesehen.

Die Datenbank liegt derzeit als `dashboard.db` relativ zum Arbeitsverzeichnis des Backendprozesses. Die Überführung in ein Benutzerverzeichnis, Rust-Bundling und Prozesssteuerung durch Electron gehören zur geplanten Auslieferung unter INT-004.

## Sequenzdiagramm

[[Sequenzdiagramm Tagesstundenplan]] beschreibt den implementierten Ablauf von der Profilauswahl über React, Electron Preload/IPC und die Rust-API bis zu SQLite und Rapla einschließlich Rückgabe und Fehleranzeige. **Prüfstand: 30.10.2026**, lokaler Frontend-Arbeitsstand auf `frontend` mit Basiscommit `b461f6a`. Dieser neuere Detailstand ergänzt den Architekturabschnitt vom 29.10.2026; eine Integration nach `main` wird damit nicht behauptet.

## ER-/Datenmodell erstellen

Die vorhandene Zeichnung ist über [[ER-Modell]] erreichbar. Sie zeigt die fünf vorhandenen Tabellen, zeichnet aber die Fremdschlüssel von Links und Notizen zu `profiles` nicht ein. Das ergänzende Diagramm unten enthält diese Beziehungen. Für den tatsächlichen Datenbestand sind die Migrationen `0001_create_profiles.sql` und `0002_create_subjects.sql` in `backend/migrations/` maßgeblich.

| Tabelle | Wesentliche Felder und Regeln |
| --- | --- |
| `profiles` | `id`, `name`, `dhbw`, `course`, `home_station_id`; Pflichtfelder. Ein Profil enthält keine Zugangsdaten und ist kein Benutzerkonto |
| `subjects` | `id`, `course_id`, `name`, `created_at`; Fachname je Kurs eindeutig mit SQLite-`NOCASE`, Name und Kurs nicht leer |
| `subject_lecturers` | `id`, `subject_id`, `name`; Name je Fach eindeutig. Tabelle vorhanden, aber kein eigener HTTP-Endpunkt und keine entsprechende Verzeichnissynchronisation implementiert |
| `subject_links` | `id`, `subject_id`, `profile_id`, `title`, `url`, `created_at`; mehrere Links je Profil und Fach möglich |
| `notes` | `id`, `subject_id`, `profile_id`, `content_md`, `created_at`, `updated_at`; genau höchstens eine Notiz je Profil/Fach-Paar |

```mermaid
erDiagram
    profiles ||--o{ subject_links : besitzt
    profiles ||--o{ notes : besitzt
    subjects ||--o{ subject_links : hat
    subjects ||--o{ notes : hat
    subjects ||--o{ subject_lecturers : hat
```

Fächer werden über die abgeleitete Kurskennung gemeinsam genutzt; zwischen Profil und Fach gibt es keinen direkten Fremdschlüssel. Die Handler prüfen die Kurszugehörigkeit zusätzlich. Links und Notizen sind profilbezogen. Fremdschlüssel verhindern verwaiste Einträge; beim Löschen der referenzierten Profile oder Fächer greifen die definierten Kaskaden. Eine HTTP-Route zum Löschen eines Profils ist dennoch nicht vorhanden.

`GET /profiles/{id}/subjects` lädt Rapla-Daten und synchronisiert Fachnamen in einer Transaktion. Neue Namen werden ergänzt, vorhandene IDs und ältere Fächer bleiben erhalten, damit zugehörige Notizen und Links nicht verschwinden. Der GET hat damit einen Speichereffekt. Bei einem Rapla-Ausfall liefert er derzeit keinen lokalen Fallback, obwohl Fächer gespeichert sind.

Veranstaltungen werden als `Lecture` aus der externen Antwort gelesen, nach Tag bzw. ISO-Woche gefiltert und nicht als Stundenplan in SQLite gespeichert. Es gibt keine persistente Veranstaltungs-ID oder `subject_id` in der Veranstaltungsantwort.

**Noch zu modellieren:** Aufgaben und Termine mit Profilbezug, Titel, Fälligkeit, Erledigungsstatus und optionaler Fachzuordnung; weitere Einstellungen sowie gegebenenfalls ein Stundenplan-Cache. Das Schema, die Löschregeln und die Migrationsfolgen dafür werden vor der Implementierung abgestimmt. Diese Tabellen sind noch nicht vorhanden.

## API-Endpunkte definieren

### Externe Daten und Fächer

Die Basisadresse ist **`http://127.0.0.1:8081`**, ohne Pfadpräfix. Der frühere Entwurf mit `/api/v1` ist nicht implementiert und wird nicht als bestehender Vertrag verwendet. Eine spätere Versionierung wäre eine eigene abgestimmte Schnittstellenänderung. Maßgeblich sind `backend/src/http/http_server.rs`, die Handler und die ausführliche Referenz [[Student Dashboard HTTP API]]; dort stehen vollständige Modelle, Validierungsregeln, Beispiele und Integrationshinweise.

| Methode | Pfad | Vorhandenes Verhalten |
| --- | --- | --- |
| GET | `/` | Textantwort als einfacher Startnachweis |
| GET | `/profiles/{id}/schedule/day?date=YYYY-MM-DD` | Veranstaltungen des ausgewählten Tages |
| GET | `/profiles/{id}/schedule/week?date=YYYY-MM-DD` | Veranstaltungen der ISO-Woche des Datums |
| GET | `/profiles/{id}/subjects` | Fachnamen synchronisieren und gespeicherte Fächer des Kurses liefern |

### Persönliche Einträge und Einstellungen

Profile speichern bereits Kurs und Heimathaltestellen-ID. Eine gesonderte Einstellungsressource und Aufgabenrouten sind noch nicht vorhanden. Implementiert sind:

| Methode | Pfad | Vorhandenes Verhalten |
| --- | --- | --- |
| GET / POST | `/profiles` | Profile auflisten bzw. anlegen |
| GET / PUT | `/profiles/{id}` | Profil lesen bzw. alle editierbaren Felder ersetzen |
| GET / POST | `/profiles/{id}/subjects/{subject_id}/links` | Fachlinks auflisten bzw. anlegen |
| PUT / DELETE | `/profiles/{id}/links/{link_id}` | Bestehenden Link ersetzen bzw. löschen |
| GET / PUT / DELETE | `/profiles/{id}/subjects/{subject_id}/notes` | Einzelne Fachnotiz lesen, anlegen/ersetzen bzw. löschen |

POST legt Profile und Links mit `201` an. Lesen und PUT liefern `200`, erfolgreiche DELETEs `204` ohne Inhalt. Die Notizroute liefert trotz pluralem Pfad genau ein Objekt je Profil/Fach-Paar; PUT ist hier ein Upsert mit `200` auch beim ersten Speichern. Linkänderungen verwenden die Link-ID, Notizoperationen die Fach-ID. PATCH ist nicht implementiert.

### Antworten und Fehlerfälle

- Profilfelder sind `name`, `dhbw`, `course`, `home_station_id`; Profil und Fach verwenden snake_case. Link- und Notizantworten verwenden camelCase, Notizinhalt heißt `contentMd`, Linkeingaben heißen `title` und `url`. Die Unterschiede bleiben bis zu einer abgestimmten Änderung Bestandteil des Vertrags.
- Veranstaltungen enthalten `startTime`, `endTime`, `name`, `lecturer`, `rooms`, `type` und `course`. Fehlende optionale Metadaten werden `null`, fehlende Räume `[]`. Zeitpunkte enthalten einen UTC-Offset; das Abfragedatum ist ein Kalenderdatum ohne Uhrzeit.
- Tag und Woche liefern direkt `Lecture[]`; ein freier Zeitraum ergibt `[]`. Das frühere Objekt mit `events`, `fetched_at` und `stale` existiert nicht. Ein Ausfall der Datenquelle ergibt einen Fehler statt eines leeren Stundenplans.
- Profilhandler liefern strukturierte JSON-Fehler. Andere Handler liefern überwiegend Statuscodes mit leerem Body, Extractorfehler teilweise Text. Ein API-weit einheitliches Fehlerformat ist noch offen. Externe Rapla-Fehler werden derzeit `502`; ein gesondertes `504` wird nicht zugesichert.
- Die konkrete Bedeutung von `400`, `404`, `413`, `415`, `422`, `500` und `502` steht in [[Student Dashboard HTTP API]]. Das Frontend muss Status, Content-Type und leere Antworten beachten.
- Die API benötigt derzeit weder Login noch Token. Loopback und Profilfilter ersetzen keine Zugriffskontrolle gegenüber anderen lokalen Prozessen; Sicherheitsentscheidungen stehen in [[05 Iterativer Entwicklungszyklus]].

### Geplante Erweiterungen und offene Verträge

| Bereich | Noch abzustimmen und umzusetzen |
| --- | --- |
| Aufgaben & Termine | Profilbezogene CRUD-Routen, Pflichtfelder Titel/Fälligkeit, optionales Fach, Erledigungsstatus, Filter und Löschregeln |
| Rückweg | Bahn-Anbieter, Nutzungsbedingungen, Start/Ziel, Abfahrt frühestens nach Vorlesungsende oder eigener Zeit, Fehler- und Zeitformat |
| Einstellungen | Auswahl des aktiven Profils im Frontend, Darstellungsmodus, Start/Ziel; `home_station_id` wird bereits gespeichert, aber noch nicht für Verbindungsabfragen verwendet |
| Stundenplan-Cache | Should-Anforderung: Alter der Daten sichtbar machen und Fallback bei Anbieterfehlern definieren |
| Wetter | Could-Anforderung: Anbieter, Ort, Antwortmodell und Kosten nur bei Aufnahme in den Umfang |

Die früher vorgeschlagenen globalen `/tasks`-, `/stations`-, `/connections`-, `/weather`- und `/settings`-Routen sind keine implementierten Endpunkte. Ihre endgültigen Pfade werden vor Umsetzung profilbezogen und gemeinsam mit den Datenmodellen festgelegt. Die Statusanzeige mit Restzeit soll aus aktuellem Stundenplan und Uhrzeit berechnet werden; sie ist noch nicht umgesetzt. Kacheln sollen unabhängig laden, damit externe Fehler lokale Einträge nicht blockieren.

## UI-Wireframes & UX planen

Die folgenden Wireframe- und UX-Festlegungen beschreiben die geplante Oberfläche. Die im Code vorhandene Zählerseite setzt sie noch nicht um.

Die Oberfläche besteht aus vier großen Kacheln auf einer gemeinsamen Dashboard-Seite. Jede Kachel bündelt zusammengehörige Informationen und macht die wichtigsten Inhalte auf einen Blick sichtbar. Die konkrete Zuordnung der Funktionen zu den vier Kacheln wird im Wireframe festgelegt.

![[UI-Design Entwurf.png|688]]

Der **Kopfbereich** zeigt den Titel „Student Dashboard“ sowie das Datum. Ganz oben informiert eine kompakte Statusanzeige über das aktuell laufende Fach und die verbleibende Zeit bis zum Veranstaltungsende. Läuft keine Veranstaltung, wird dies entsprechend angezeigt. Als optionale Erweiterung (Could, F6) steht neben dem Datum das Wetter mit Temperatur und Wetterzustand. Ein zusätzlicher Untertitel ist nicht vorgesehen.

Neben den Einstellungen befindet sich ein Schalter zum Wechsel zwischen Light Mode und Dark Mode. Beide Darstellungen verwenden dieselbe Anordnung und dieselben Funktionen.

Aufgaben können optional einem Fach zugeordnet werden. Das Fach ist direkt am Aufgabeneintrag sichtbar und kann beim Anlegen oder Bearbeiten ausgewählt werden.

Das Dashboard soll den Zugriff gegenüber dem manuellen Öffnen der einzelnen Plattformen vereinfachen. Kurze Bedienwege und eine übersichtliche Darstellung stehen deshalb im Mittelpunkt:

- **Sofortiger Überblick:** Häufig benötigte Informationen sind direkt auf dem Dashboard einsehbar, ohne zunächst weitere Ansichten öffnen zu müssen.
- **Wenige Klicks:** Häufige Aktionen sind direkt aus der jeweiligen Kachel erreichbar. Zusätzliche Details und Bearbeitungsfunktionen werden bei Bedarf innerhalb derselben Seite geöffnet.
- **Einfache Orientierung:** Klare Überschriften, einheitliche Bedienelemente und eine auf die wesentlichen Inhalte begrenzte Darstellung erleichtern die Nutzung.

## Barrierefreiheit berücksichtigen

Die Gestaltung orientiert sich an WCAG 2.2, Stufe AA. Für das Dashboard werden folgende Punkte berücksichtigt:

- **Tastaturbedienung:** Alle Funktionen sind ohne Maus erreichbar. Die Tab-Reihenfolge folgt dem Aufbau der Oberfläche; der Tastaturfokus ist deutlich sichtbar. Beim Öffnen und Schließen von Dialogen wird der Fokus gezielt gesetzt und anschließend zum auslösenden Element zurückgeführt.
- **Kontraste:** Light Mode und Dark Mode werden getrennt geprüft. Normaler Text erreicht mindestens ein Kontrastverhältnis von 4,5:1 zum Hintergrund. Auch Bedienelemente und Fokusmarkierungen sind gut erkennbar.
- **Vergrößerung und flexibles Layout:** Bei 200 % Textvergrößerung bleiben Inhalte und Funktionen zugänglich. Die vier Kacheln dürfen dafür untereinander angeordnet werden, statt Schrift zu verkleinern oder Inhalte abzuschneiden.
- **Informationen als Text:** Zustände werden zusätzlich zu Farben oder Symbolen textlich vermittelt, beispielsweise „Überfällig“ bei Aufgaben und „Noch 35 Min.“ neben dem Fortschrittsbalken.
- **Beschriftungen:** Eingabefelder besitzen feste Labels. Symbolbuttons erhalten eindeutige zugängliche Namen wie „Notiz bearbeiten“. Der Modusschalter vermittelt seinen aktuellen Zustand.
- **Screenreader:** Die Kacheln erhalten eine klare Überschriftenstruktur. Semantische HTML-Elemente werden für Buttons, Links und Formularfelder verwendet. Vorlesungslinks sind ihrem Fach eindeutig zugeordnet.
- **Bedienflächen:** Schaltflächen und Checkboxen erhalten ausreichend große Klickflächen und Abstand. Funktionen und wichtige Hinweise sind auch ohne Hover zugänglich.
- **Aktualisierungen und Fehler:** Automatische Aktualisierungen verschieben den Fokus nicht. Der Countdown wird nicht fortlaufend vom Screenreader angesagt. Wichtige Status- und Fehlermeldungen werden zugänglich ausgegeben; bei Speicherfehlern bleiben Eingaben erhalten.

**Geplante Prüfung:** Alle Kernfunktionen vollständig per Tastatur bedienen, die Oberfläche bei 200 % Vergrößerung testen, Kontraste in beiden Modi messen und einen Durchlauf mit einem Screenreader durchführen. Festgestellte Probleme und Korrekturen werden dokumentiert.

## Aufwand, Meilensteine & Projektplan schätzen

**Terminrahmen:** Nach aktueller Angabe ist die Abgabe voraussichtlich zum Semesterende, grob Mitte Dezember 2026. Ein verbindliches Datum ist noch nicht bestätigt. Verfügbare Stunden pro Person sind noch offen; deshalb sind weder belastbare Stundenbudgets noch datierte Zwischenmeilensteine festgelegt.

Der folgende Ablauf ist ein Planungsentwurf anhand der Abhängigkeiten. Die vorhandenen Aufgaben in [[Todos.base]] bleiben die Quelle für Zuständigkeit und Status; fehlende fachliche Arbeitspakete werden vor Beginn als Aufgaben mit Kriterien angelegt.

| Meilenstein | Ergebnis / Abnahme | Stand und Abhängigkeit |
| --- | --- | --- |
| M1 – Entwicklungsgrundlage | Main-Schutz, Reviewablauf, Frontend-/Backend-CI einschließlich HTTP-Startnachweis | Erreicht: INT-002, INT-003 und ORG-001; Nachweise in [[04 Entwicklungssetup]] |
| M2 – Durchgängiger Kernablauf | Profil auswählen, Stundenplan/Fächer laden, Fachlink und Notiz speichern und nach Neustart wieder öffnen | Offen; vorhandene Backendfunktionen mit echter Oberfläche verbinden, Verbindungsweg und Frontendtests klären |
| M3 – Vollständiger Must-Umfang | Aufgaben/Termine und Rückweg einschließlich Eingabe-, Leer- und Fehlerfällen nutzbar | Offen; Datenmodell und Bahn-Anbieter festlegen, Aufgaben in Backend, Frontend und Integration aufteilen |
| M4 – Qualitätsabnahme | Alle Must-Kriterien geprüft; Sicherheits-, Offline-, Tastatur-, Kontrast- und Vergrößerungstests dokumentiert, kritische Fehler behoben | Offen; nach Funktionen bzw. fortlaufend pro Iteration, keine Verschiebung aller Tests auf das Projektende |
| M5 – Auslieferung und Abgabe | Geprüfter Desktop-Kandidat, Installations-/Neustartprüfung und vollständige Dokumentation | Offen: [[INT-004 Desktop-Auslieferung und Releaseablauf umsetzen]]; Zielplattform und Abgabetermin bestätigen |

Für jedes offene Arbeitspaket werden Umsetzung, Tests, Review, Dokumentation und Integration gemeinsam geschätzt. Nach der ersten durchgängigen Funktion werden Schätzung und Restaufwand anhand tatsächlicher Arbeit überprüft. Parallel arbeiten beide Personen an abgegrenzten Backend-/Frontendaufgaben; Integration erfolgt über `main` gemäß Zusammenarbeitskonzept.

**Noch benötigte Planungsdaten:** verfügbare Stunden je Person, verbindlicher Abgabetermin, Aufwand je Paket und vereinbarter Puffer. Erst damit wird geprüft, ob M2–M5 im Zeitrahmen liegen. Bei Engpässen werden zunächst Could-Erweiterungen zurückgestellt; eine Reduktion von F1–F5 als Must-Umfang braucht eine gemeinsame Scope-Entscheidung und aktualisierte Kriterien in [[02 Problemstellung]].

**Wesentliche Risiken:** noch kaum fachliches Frontend, fehlende Frontendtests, externe Bahn-Schnittstelle, Rapla-Abhängigkeit ohne Offline-Fallback und offene Desktopintegration. Frühzeitiger M2-Durchstich und früher Paketkandidat sollen Integrationsrisiken sichtbar machen; Risiken bleiben bis zu tatsächlichen Prüfungen offen.

## Kostenplanung festhalten

Tatsächlich sind nach aktueller Angabe keine Ausgaben geplant. Daraus folgt weder ein bestätigtes Nullkostenangebot aller Dienste noch ein festgelegtes Projektbudget. Ob für die Bewertung zusätzlich ein fiktives Hosting-/Betriebsszenario verlangt wird, muss noch geklärt werden.

Als Grundlage der fiktiven Rechnung ist die Desktop-Auslieferung abgestimmt: Produktbetrieb und SQLite liegen lokal; Hosting beträfe Download-/Release-Dateien oder eine Projektseite, Signierung ist eine optionale Kostenposition. Die Hostingvorgabe bleibt zu klären. Ein zentraler Produktserver ist kein Bestandteil der umgesetzten Architektur. Falls er für das fiktive Szenario verlangt wird, werden seine zusätzlichen Kosten und Architekturfolgen als Alternative getrennt dargestellt.

| Kostenposition | Rechenbasis für die spätere Schätzung | Aktueller Stand |
| --- | --- | --- |
| Entwicklungsaufwand | Stunden je Person × vereinbarter fiktiver Stundensatz | Stunden und Satz offen; keine erfundenen Personalkosten |
| Repository und CI | Tarif, Buildminuten, Runner und Artefaktspeicher | Vorhandener GitHub-Zugang; GitHub Pro ist dokumentiert. Zusätzliche Projektkosten und nutzbare Kontingente prüfen |
| Release-/Downloadhosting | Dateigröße × Downloads, Aufbewahrung, gegebenenfalls Domain | Bedarf und fiktives Hostingmodell offen |
| Externe APIs | Anbieter, Kontingent, Abfragen und Nutzungsbedingungen | Rapla wird verwendet; Bahn-Anbieter und mögliche Kosten offen |
| Signierung / weitere Plattformen | Zertifikat, Laufzeit, Zielplattform und Testzugang | Optionaler Umfang und Preise nicht festgelegt |
| Wartung / End-of-Life | Pflegeaufwand, Betriebsdauer, Datenübergabe | Verantwortlichkeit und Unterstützungszeitraum offen |

Einmalige und laufende Kosten werden getrennt summiert; für laufende Kosten ist ein vereinbarter Betrachtungszeitraum nötig. Zahlen werden erst mit datierter Preisquelle und nachvollziehbarer Nutzungsannahme eingetragen. Fiktive Kalkulation und tatsächliche Ausgaben bleiben getrennt. Ein Kostenvergleich ist bis zur Klärung dieser Angaben ausdrücklich unvollständig.

## Deployment-/Auslieferungsstrategie definieren

Das Dashboard wird als lokale Desktop-Anwendung ausgeliefert. Das Electron-Paket soll die Rust-API für dasselbe Zielsystem enthalten und ihren Prozessstart sowie das Beenden verwalten. Persönliche Daten liegen in einer lokalen SQLite-Datenbank im Benutzerverzeichnis.

Der Vorschlag für die erste Auslieferung ist Windows x64. Weitere Zielplattformen, Code Signing und automatische Updates werden gesondert eingeplant. Releases entstehen aus geprüften Main-Commits; Paketprüfung und bewusste Veröffentlichung sind in [[CI-CD - Konzept#7. Paketierung und lokale Laufzeit]] und [[CI-CD - Konzept#8. Releaseablauf]] beschrieben. Diese Paketierung ist noch nicht implementiert.

## End-of-Life-Planung dokumentieren

Der folgende Ablauf ist ein Vorschlag für das Projektende bzw. eine spätere Einstellung des Supports. Ein festes Enddatum und eine zugesagte Wartungsdauer sind noch nicht vereinbart; die Abgabe beendet den Support nicht automatisch.

1. Letzten unterstützten Stand, bekannte Einschränkungen und Ende weiterer Updates verständlich dokumentieren. Bei Ausfall eines externen Anbieters betroffene Kacheln als nicht verfügbar kennzeichnen; lokale Einträge sollen nutzbar bleiben.
2. Vor Updates oder einer letzten Migration eine konsistente Sicherung persönlicher Daten ermöglichen und Wiederherstellung prüfen. Wegen SQLite-WAL genügt das unkoordinierte Kopieren nur von `dashboard.db` während laufender Schreibzugriffe nicht. Ein implementierter Export-/Backupablauf fehlt derzeit.
3. Datenübernahme beschreiben: gewünschte Exportformate für Notizen und Aufgaben abstimmen. Export ist bislang Could-Umfang und darf nicht als vorhandene Funktion zugesichert werden. Falls er entfällt, ist ein geprüfter Sicherungs-/Übergabeweg für die lokale Datenbank erforderlich.
4. Deinstallation und Datenlöschung trennen. Persönliche Daten nicht ungefragt entfernen; Speicherort und bewusste Löschmöglichkeit dokumentieren. Den endgültigen Benutzerpfad legt INT-004 fest.
5. Letzten geprüften Quell- und Paketstand mit Version, Commit, Prüfsummen und Einschränkungen nachvollziehbar zuordnen. Veraltete verwundbare Pakete nicht als aktuell empfehlen. Für ein späteres Zurückrollen die Datenbankverträglichkeit prüfen.
6. Falls Hosting oder eigene API-Zugänge eingerichtet werden: Abschaltung, Downloads, auslaufende Gebühren und Entzug von Zugangsdaten planen. Persönliche Daten liegen nach der vorgesehenen Architektur nicht auf einem eigenen Projektserver.

**Offene Entscheidungen:** Wartungsverantwortung, Unterstützungszeitraum, Datenexport-/Sicherungsumfang, Aufbewahrung der Release-Dateien und gegebenenfalls Abschalttermin. Vor einer tatsächlichen Veröffentlichung mit dem Auslieferungsumfang abstimmen.
