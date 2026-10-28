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

## Tech-Stack wählen

Vorgesehener Tech-Stack aus dem Projektstart:

- **Frontend:** React + Electron
- **Backend:** Lokal laufende API in Rust, die Daten verschiedener externer APIs für das Frontend bereitstellt
- **Datenbank:** SQLite
- **Externe Datenquellen:** dhbw.app für den Stundenplan und eine Bahn-API für die Rückweg-Planung; die konkrete Bahn-Schnittstelle ist noch festzulegen.

## Architektur & Komponenten planen

Das Frontend fragt externe Daten über die eigene Rust-API ab. Diese übernimmt die Anbindung der unterschiedlichen Dienste und stellt die benötigten Informationen in einem einheitlichen Datenformat bereit.

```mermaid
flowchart LR
    Frontend[React-Frontend in Electron] <--> Backend[Lokale Rust-API]
    Backend <--> Stundenplan[Stundenplan-API]
    Backend <--> Bahn[Bahn-API]
```

- **Frontend:** Darstellung der Daten, Benutzereingaben sowie Lade- und Fehlermeldungen.
- **Rust-API:** Entgegennahme und Prüfung der Anfragen, Abruf und Aufbereitung externer Daten sowie einheitliche Fehlerantworten.
- **API-Anbindungen:** Je externer Datenquelle eine getrennte Komponente, damit Änderungen an einem Anbieter gezielt angepasst werden können.
- **Lokale Datenhaltung:** SQLite für persönliche Notizen, Aufgaben, Links und Einstellungen gemäß den Anforderungen aus [[02 Problemstellung]].

Die Rust-API läuft auf demselben Rechner wie die Electron-Anwendung. Das Frontend spricht sie über eine lokale Schnittstelle an. Persönliche Daten werden in einer lokalen SQLite-Datenbank gespeichert. Für den Abruf aktueller Stundenplan- und Bahndaten ist eine Internetverbindung erforderlich.

## ER-/Datenmodell erstellen

## API-Endpunkte definieren

**Vorschlag:** Die lokale Rust-API stellt sowohl aufbereitete externe Daten als auch die persönlichen Einträge aus SQLite bereit. Das Frontend verwendet HTTP mit dem gemeinsamen Pfadpräfix `/api/v1`; Anfragen und Antworten verwenden JSON. Die API lauscht ausschließlich auf der lokalen Loopback-Adresse. Der konkrete Port wird beim Entwicklungssetup festgelegt.

### Externe Daten und Fächer

Die folgenden Pfade werden um `/api/v1` ergänzt. Sie beschreiben unsere eigene Schnittstelle; die Zuordnung zu den tatsächlichen Anbieter-Endpunkten erfolgt bei der jeweiligen API-Anbindung.

| Methode | Pfad | Zweck / Parameter |
| --- | --- | --- |
| GET | `/subjects` | Bekannte Fächer mit stabiler interner `id` und `name` für die Zuordnung von Notizen, Aufgaben und Links liefern. |
| GET | `/schedule?date=YYYY-MM-DD` | Veranstaltungen für den ausgewählten Tag und den in den Einstellungen hinterlegten Kurs abrufen. |
| GET | `/stations?query=Suchtext` | Haltestellen für die Auswahl von Start und Ziel suchen; Ergebnisse enthalten `id` und `name`. |
| GET | `/connections` | Verbindungen abrufen. Pflichtparameter: `from_id` und `to_id` für die Haltestellen sowie `departure` für den frühesten Abfahrtszeitpunkt. |
| GET | `/weather` | **Could:** Wetter für den in den Einstellungen festgelegten Ort abrufen. |

Eine Veranstaltung enthält `id`, `subject_id`, `title`, `room`, `lecturer`, `starts_at` und `ends_at`; fehlende Raum- oder Dozentenangaben werden als `null` zurückgegeben. Eine Verbindung enthält Abfahrts- und Ankunftszeit, Start, Ziel sowie die einzelnen Fahrtabschnitte mit Linie und Haltestellen. Das Wetter liefert Ort, Temperatur in °C, Wetterzustand und Beobachtungszeitpunkt.

Die Statusanzeige ermittelt das Frontend aus dem heutigen Stundenplan und der aktuellen Uhrzeit. Die Restzeit wird lokal aktualisiert. Für die Heimfahrt übergibt es das Vorlesungsende oder eine selbst gewählte Abfahrtszeit an `/connections`.

### Persönliche Einträge und Einstellungen

| Ressource | Endpunkte | Inhalt |
| --- | --- | --- |
| Aufgaben & Termine | `GET /tasks`, `POST /tasks`, `PATCH /tasks/{id}`, `DELETE /tasks/{id}` | `title`, `due_date`, optional `subject_id`, `completed`. Die Liste kann über `subject_id` und `completed` gefiltert werden. |
| Notizen | `GET /notes`, `POST /notes`, `PATCH /notes/{id}`, `DELETE /notes/{id}` | `subject_id`, `content`. Optionaler Listenfilter: `subject_id`. |
| Vorlesungs-Links | `GET /links`, `POST /links`, `PATCH /links/{id}`, `DELETE /links/{id}` | `subject_id`, `label`, `url`. Optionaler Listenfilter: `subject_id`. |
| Einstellungen | `GET /settings`, `PATCH /settings` | Kurskennung, Start- und Zielhaltestelle, Darstellungsmodus (`light` oder `dark`) sowie optional der Wetterort. |

Alle persönlichen Einträge erhalten eine stabile `id`. Beim Anlegen einer Aufgabe sind `title` und `due_date` erforderlich; `completed` ist zunächst `false`. `subject_id` darf bei Aufgaben `null` sein. Notizen und Links werden einem vorhandenen Fach zugeordnet. `PATCH` ändert ausschließlich die übergebenen Felder; `subject_id: null` entfernt die Fachzuordnung einer Aufgabe. Leere Aufgabentitel, unbekannte Fach-IDs und Links ohne gültige HTTP-/HTTPS-URL werden abgewiesen.

### Antworten und Fehlerfälle

- **Erfolg:** `200` beim Lesen und Ändern, `201` beim Anlegen und `204` beim Löschen. Listen werden als JSON-Arrays zurückgegeben; keine Einträge oder keine gefundenen Verbindungen ergeben eine leere Liste. Der Stundenplan verwendet das nachfolgend beschriebene Antwortobjekt mit einer Veranstaltungsliste.
- **Datumsformat:** Fälligkeiten und ausgewählte Tage als `YYYY-MM-DD`; Zeitpunkte als ISO-8601-Zeitstempel mit Zeitzonenoffset. Die Restzeit wird aus Zeitpunkten berechnet.
- **Fehler:** `400` für ungültige oder fehlende Eingaben, `404` für nicht vorhandene Einträge, `502` bei fehlgeschlagenen externen Abfragen, `504` bei deren Zeitüberschreitung und `500` bei internen Speicherfehlern.
- **Fehlerformat:** Einheitlich `{"error":{"code":"UPSTREAM_UNAVAILABLE","message":"Stundenplandaten sind derzeit nicht verfügbar."}}`; Code und Meldung beschreiben den jeweiligen Fehler.
- **Unabhängige Kacheln:** Das Frontend lädt die Bereiche getrennt, damit ein Ausfall einer externen Datenquelle die lokalen Aufgaben und Notizen nicht blockiert.
- **Stundenplan-Antwort:** `/schedule` liefert ein Objekt mit `events`, `fetched_at` und `stale`. `events` ist die Veranstaltungsliste, `fetched_at` der Zeitpunkt des letzten erfolgreichen Abrufs und `stale` bei frisch geladenen Daten `false`. Ein freier Tag ergibt `events: []`.
- **Optionaler Stundenplan-Cache (Should):** Bei einem API-Ausfall können gespeicherte Daten mit `stale: true` und ihrem ursprünglichen Abrufzeitpunkt angezeigt werden. Ohne vorhandene Daten wird ein Fehler zurückgegeben. Das Antwortformat bleibt mit und ohne Cache gleich.

## UI-Wireframes & UX planen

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

## Kostenplanung festhalten

## Deployment-/Auslieferungsstrategie definieren

Das Dashboard wird als lokale Desktop-Anwendung ausgeliefert. Das Electron-Paket soll die Rust-API für dasselbe Zielsystem enthalten und ihren Prozessstart sowie das Beenden verwalten. Persönliche Daten liegen in einer lokalen SQLite-Datenbank im Benutzerverzeichnis.

Der Vorschlag für die erste Auslieferung ist Windows x64. Weitere Zielplattformen, Code Signing und automatische Updates werden gesondert eingeplant. Releases entstehen aus geprüften Main-Commits; Paketprüfung und bewusste Veröffentlichung sind in [[CI-CD - Konzept#7. Paketierung und lokale Laufzeit]] und [[CI-CD - Konzept#8. Releaseablauf]] beschrieben. Diese Paketierung ist noch nicht implementiert.

## End-of-Life-Planung dokumentieren
