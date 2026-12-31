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

| Bereich | Technologie | Begründung |
| --- | --- | --- |
| Frontend | React, TypeScript | Wiederverwendbare Komponenten und typisierte Schnittstellen |
| Desktop | Electron, Electron Vite | Desktop-Anwendung mit Webtechnologien |
| Backend | Rust, Axum, Tokio | Typsicherheit, asynchrone Verarbeitung und HTTP-Schnittstellen |
| Externe Abfragen | Reqwest | Abruf der Stundenplan- und Verbindungsdaten |
| Datenbank | SQLite, SQLx | Lokale Speicherung ohne separaten Datenbankserver |

## Architektur & Komponenten planen

Das Dashboard ist als lokale Desktop-Anwendung geplant. Der Nutzer benötigt kein Benutzerkonto. Persönliche Einträge werden auf dem Rechner gespeichert. Für Stundenplan und Bahnverbindungen werden externe Datenquellen abgefragt.

```mermaid
flowchart LR
    UI[React] --> Electron[Electron / IPC]
    Electron --> API[Rust / Axum]
    API <--> DB[(SQLite)]
    API --> Rapla[dhbw.app / Rapla]
    API -. geplant .-> Bahn[Bahn-API]
```

- Frontend: Darstellung, Eingaben, Ladezustände und Fehlermeldungen.
- Electron: Desktop-Laufzeit, Verbindung zwischen Oberfläche und Backend, Öffnen externer Links.
- Backend: Verarbeitung der Anfragen, Validierung, Fachlogik und Anbindung externer Dienste.
- Datenbank: Speicherung von Profilen, Fächern, Links und Notizen. Die Speicherung von Aufgaben ist geplant.
- Externe Dienste werden getrennt angebunden, damit ein Ausfall nicht die gesamte Anwendung blockiert.
- Die lokale Schnittstelle soll nur über Loopback erreichbar sein. Eine zusätzliche Absicherung gegen fremde lokale Prozesse ist vor der Auslieferung zu entscheiden.

## Sequenzdiagramm

Der folgende Zielablauf umfasst die freie Datumswahl. Der implementierte Abruf für den heutigen Tag ist im [[Sequenzdiagramm Tagesstundenplan]] dokumentiert.

```mermaid
sequenceDiagram
    actor S as Studierender
    participant UI as Dashboard
    participant E as Electron
    participant B as Rust-API
    participant DB as SQLite
    participant R as Rapla
    S->>UI: Profil und Datum auswählen
    UI->>E: Stundenplan anfragen
    E->>B: Anfrage weiterleiten
    B->>DB: Kurs des Profils ermitteln
    DB-->>B: Kurskennung
    B->>R: Stundenplan abrufen
    alt Abruf erfolgreich
        R-->>B: Veranstaltungen
        B-->>E: Veranstaltungen des gewählten Tages
        E-->>UI: Tagesplan
        UI-->>S: Tagesplan anzeigen
    else Abruf fehlgeschlagen
        R-->>B: Fehler
        B-->>E: Fehlerstatus
        E-->>UI: Fehler weiterleiten
        UI-->>S: Fehlermeldung anzeigen
    end
```

Bei einem freien Tag wird ein Hinweis angezeigt. Ein Ausfall des Anbieters darf nicht als freier Tag angezeigt werden.

## ER-/Datenmodell erstellen

| Tabelle | Felder |
| --- | --- |
| profiles | id, name, dhbw, course, home_station_id |
| subjects | id, course_id, name, created_at |
| subject_lecturers | id, subject_id, name |
| subject_links | id, subject_id, profile_id, title, url, created_at |
| notes | id, subject_id, profile_id, content_md, created_at, updated_at |
| tasks | id, profile_id, optionale subject_id, title, due_date, completed (Entwurf) |

```mermaid
erDiagram
    profiles ||--o{ subject_links : besitzt
    profiles ||--o{ notes : besitzt
    profiles ||--o{ tasks : besitzt
    subjects ||--o{ subject_links : hat
    subjects ||--o{ notes : hat
    subjects ||--o{ subject_lecturers : hat
    subjects o|--o{ tasks : zugeordnet
```

- Fächer werden nach Kurs gruppiert und sind innerhalb eines Kurses eindeutig.
- Links und Notizen gehören jeweils zu einem Profil und Fach.
- Pro Profil und Fach kann es mehrere Links, aber höchstens eine Notiz geben.
- Aufgaben gehören zu einem Profil und können optional einem Fach zugeordnet werden.
- Fremdschlüssel verhindern ungültige Zuordnungen. Löschregeln müssen vor der Umsetzung festgelegt werden, insbesondere für Aufgaben und das Löschen von Fächern.
- Stundenplandaten werden extern abgerufen. Ein lokaler Cache ist eine mögliche Erweiterung.

Weitere Darstellung: [[ER-Modell]]. Das Aufgabenmodell ist ein Entwurf für die Erweiterung des Schemas.

## API-Endpunkte definieren

Vorgesehene lokale HTTP-Schnittstelle: `http://127.0.0.1:8081`.

### Externe Daten und Fächer

| Methode | Pfad | Zweck |
| --- | --- | --- |
| GET | / | Erreichbarkeit prüfen |
| GET | /profiles/{id}/schedule/day?date=YYYY-MM-DD | Tagesplan abrufen |
| GET | /profiles/{id}/schedule/week?date=YYYY-MM-DD | Wochenplan abrufen |
| GET | /profiles/{id}/subjects | Fächer des Profilkurses abrufen |

### Persönliche Einträge und Einstellungen

| Methode | Pfad | Zweck |
| --- | --- | --- |
| GET, POST | /profiles | Profile auflisten und anlegen |
| GET, PUT | /profiles/{id} | Profil abrufen und bearbeiten |
| GET, POST | /profiles/{id}/subjects/{subject_id}/links | Links abrufen und anlegen |
| PUT, DELETE | /profiles/{id}/links/{link_id} | Link bearbeiten und löschen |
| GET, PUT, DELETE | /profiles/{id}/subjects/{subject_id}/notes | Notiz abrufen, speichern und löschen |

Die Schnittstelle für Aufgaben, Einstellungen und Bahnverbindungen wird vor der jeweiligen Umsetzung festgelegt. Sie soll sich am gleichen Aufbau orientieren.

### Antworten und Fehlerfälle

- Erfolgreiche Abfragen liefern die benötigten Daten, erfolgreiche Löschvorgänge können ohne Antwortinhalt bestätigt werden.
- Ungültige Eingaben, fehlende Einträge, Speicherfehler und Ausfälle externer Dienste werden durch passende HTTP-Statuscodes unterschieden.
- Leere Ergebnisse gelten nicht als Fehler.
- Das genaue Format der Anfragen und Antworten wird in [[Student Dashboard HTTP API]] dokumentiert.

### Geplante Erweiterungen und offene Verträge

- Bahn-Anbieter auswählen und Abfrage von Start, Ziel und frühester Abfahrtszeit definieren.
- Aufgabenverwaltung mit Fälligkeit, Erledigungsstatus und optionalem Fachbezug.
- Lage der Datenbank, Einstellungen und Auswahl des aktiven Profils festlegen.
- Optional: Stundenplan-Cache und Wetteranzeige. Datenalter bzw. fehlende Aktualität sichtbar machen.

## UI-Wireframes & UX planen

![[UI-Design Entwurf.png|688]]

- Eine zentrale Dashboard-Seite mit vier Kacheln für zusammengehörige Inhalte.
- Kopfbereich mit Datum, aktueller Veranstaltung und verbleibender Vorlesungszeit.
- Häufige Aktionen direkt aus der jeweiligen Kachel erreichen.
- Notizen, Aufgaben und Links ohne unnötige Wechsel zwischen Ansichten bearbeiten.
- Fachzuordnungen bei Aufgaben sichtbar machen.
- Light Mode und Dark Mode mit gleichem Aufbau.
- Optionale Wetteranzeige neben dem Datum.

## Barrierefreiheit berücksichtigen

Die Gestaltung orientiert sich an WCAG 2.2, Stufe AA.

- Alle Funktionen sind mit der Tastatur erreichbar. Der Fokus ist sichtbar.
- Normaler Text erreicht in beiden Farbmodi mindestens 4,5:1 Kontrast. Auch Bedienelemente müssen gut erkennbar sein.
- Bei 200 % Vergrößerung bleiben Inhalte lesbar und Funktionen erreichbar. Kacheln können untereinander angeordnet werden.
- Fehler, überfällige Aufgaben und andere Zustände werden nicht nur durch Farbe angezeigt.
- Formulare und Symbolbuttons erhalten verständliche Beschriftungen.
- Semantische Elemente, klare Überschriften und sinnvolle Benennung für Screenreader.
- Ausreichend große Bedienflächen und keine Funktionen, die nur per Hover erreichbar sind.
- Automatische Aktualisierungen dürfen den Fokus nicht verschieben. Der Countdown soll nicht ständig vorgelesen werden.

Prüfung nach [[Fachdokumente/Testverfahren|Testverfahren]] und den Abnahmekriterien im [[Fachdokumente/Anforderungen|Anforderungskatalog]].

## Aufwand, Meilensteine & Projektplan schätzen

| Meilenstein | Ergebnis |
| --- | --- |
| M1 Entwicklungsgrundlage | Entwicklungsumgebung, Git-Regeln und CI einrichten |
| M2 Erste Kernfunktionen | Profil, Stundenplan, Links und Notizen durchgängig nutzbar |
| M3 Must-Umfang | Aufgabenverwaltung und Heimfahrtplanung integrieren |
| M4 Qualitätssicherung | Alle Must-Anforderungen, Fehlerfälle, Sicherheit und Bedienbarkeit prüfen |
| M5 Auslieferung | Installationspaket testen und Dokumentation abschließen |

- Aufgaben und Verantwortlichkeiten im [[Todos.base|Kanban-Board]] festlegen.
- Aufwand je Aufgabe einschließlich Entwicklung, Tests, Review und Dokumentation schätzen.
- Abgabetermin, verfügbare Stunden und Zeitpuffer gemeinsam festlegen.
- Bei Zeitproblemen optionale Funktionen zurückstellen. Änderungen an Must-Anforderungen gemeinsam beschließen.
- Risiken: Ausfälle externer Dienste, Aufwand der Bahn-Anbindung, Offline-Nutzung und Paketierung für das Zielsystem.

Ein konkreter Terminplan mit Stundenangaben muss noch ergänzt werden.

## Kostenplanung festhalten

Für die lokale Anwendung ist kein eigener Produktserver vorgesehen. Tatsächliche und fiktive Kosten werden getrennt betrachtet.

| Position | Berechnungsgrundlage |
| --- | --- |
| Entwicklung | Geschätzte Stunden × fiktiver Stundensatz |
| Repository und CI | Tarif, Buildminuten und Speicher |
| Downloadhosting | Paketgröße, Downloads und Speicherdauer |
| Externe APIs | Kontingente und Abfragekosten je Anbieter |
| Signierung | Zertifikat und Laufzeit, falls erforderlich |
| Wartung | Pflegeaufwand und Unterstützungszeitraum |

Einmalige und laufende Kosten getrennt berechnen. Preise und Annahmen dokumentieren. Eine konkrete Kostenschätzung folgt, sobald Arbeitsaufwand und Anbieter feststehen.

## Deployment-/Auslieferungsstrategie definieren

- Electron-Installationspaket mit passender Rust-Anwendung für das Zielsystem erstellen.
- Backend beim Start der Anwendung automatisch starten und beim Schließen beenden.
- SQLite im Benutzerverzeichnis ablegen, getrennt von den Installationsdateien.
- Windows x64 als erste Zielplattform vorsehen. Weitere Plattformen, Signierung und automatische Updates separat entscheiden.
- Releases aus geprüften Main-Commits erstellen, installieren und auf Neustart sowie Datenpersistenz prüfen.
- Version, Commit und bekannte Einschränkungen dokumentieren.

Details zur Paketierung und Veröffentlichung: [[CI-CD Konzept]].

## End-of-Life-Planung dokumentieren

- Wartungszeitraum, letzte unterstützte Version und Ende des Supports festlegen.
- Nutzerdaten vor der letzten Migration oder Deinstallation sichern. Bei SQLite auf eine konsistente Sicherung achten, insbesondere bei Verwendung von WAL.
- Einen geeigneten Weg zur Datenübernahme oder Wiederherstellung vorsehen. Ein Export von Notizen und Aufgaben bleibt eine optionale Produktfunktion.
- Deinstallation und endgültige Löschung persönlicher Daten trennen.
- Letzte Version mit Commit, Prüfsummen und Einschränkungen dokumentieren. Bei einer Rückkehr zu älteren Versionen die Datenbankkompatibilität beachten.
- Gegebenenfalls Hosting, API-Zugänge und laufende Kosten beenden.

Wartungsverantwortung, Unterstützungszeitraum und genaue Datenübergabe sind vor der Veröffentlichung festzulegen.
