---
projekt: Student Dashboard
typ: Sequenzdiagramm
cssclasses:
  - sequence-compact
erstellt: 2026-10-30
tags:
  - dokumentation
  - architektur
  - stundenplan
---

# Sequenzdiagramm: Tagesstundenplan laden

**Prüfstand: 30.10.2026.** Grundlage ist der gelesene lokale Arbeitsstand im Frontend-Worktree auf Branch `frontend` mit Basiscommit `b461f6a`. Das Diagramm beschreibt den dort implementierten Abrufweg aus [[FE-007 Tagesstundenplan fuer ausgewaehltes Profil anzeigen]]. Eine Integration nach `main` wird damit nicht vorausgesetzt. Der ältere Architekturabschnitt in [[03 Lösungskonzept]] hat einen eigenen Prüfstand.

**Voraussetzungen:** Das Rust-Backend läuft auf `http://127.0.0.1:8081`. Ein gespeichertes Profil ist ausgewählt. Der dargestellte Ablauf beginnt beim Auswählen des Profils; das vorherige Laden der Profilliste ist nicht enthalten.

```mermaid
%%{init: {"sequence": {"actorMargin": 25, "width": 130, "height": 40, "messageMargin": 25, "actorFontSize": 16, "messageFontSize": 16, "noteFontSize": 16, "mirrorActors": false}}}%%
sequenceDiagram
    autonumber
    actor Student
    participant UI as React / TimetableCard
    participant Preload as Electron Preload
    participant Main as Electron Main
    participant API as Rust / Axum
    participant DB as SQLite
    participant Rapla as dhbw.app / Rapla

    Student->>UI: Profil auswählen
    UI->>UI: Tagesdatum in Europe/Berlin bestimmen
    UI-->>Student: Ladezustand anzeigen
    UI->>Preload: window.api.getDaySchedule(profileId, date)
    Preload->>Main: IPC dashboard:schedule:day
    Main->>Main: Absender, Profil-ID und Datum prüfen
    Note over Main,API: HTTP-Aufruf mit 10 Sekunden Client-Timeout
    Main->>API: GET /profiles/{id}/schedule/day?date=YYYY-MM-DD
    API->>DB: Profil anhand der ID laden
    DB-->>API: Profil mit Standort und Kurs
    API->>API: Rapla-Kurskennung ableiten
    API->>Rapla: GET /rapla/lectures/{course}/events?archived=true

    alt Rapla-Abruf erfolgreich
        Rapla-->>API: Veranstaltungen des Kurses
        API->>API: Nach Tagesdatum filtern und nach Startzeit sortieren
        API-->>Main: HTTP 200 mit Lecture[]
    else Rapla-Abruf fehlgeschlagen
        Rapla-->>API: Netzwerk-, HTTP- oder Datenfehler
        API-->>Main: HTTP 502
    end

    Main->>Main: HTTP-Status und bei Erfolg JSON-Struktur prüfen
    alt Gültige Stundenplanantwort
        Main-->>Preload: ApiResult mit ok=true und Lecture[]
        Preload-->>UI: Promise mit Lecture[] erfüllen
        alt Veranstaltungen vorhanden
            UI-->>Student: Uhrzeiten, Fächer, Räume und Dozenten anzeigen
        else Keine Veranstaltungen
            UI-->>Student: Hinweis auf vorlesungsfreien Tag anzeigen
        end
    else Abruf oder Antwort fehlerhaft
        Main-->>Preload: ApiResult mit ok=false und Fehlermeldung
        Preload-->>UI: Promise mit Error ablehnen
        UI-->>Student: Fehlermeldung anzeigen
    end
```

## Weitere Abbruchfälle

Diese Fälle beenden den Abruf vorzeitig; nachfolgende Aufrufe des Erfolgswegs entfallen.

| Auslöser | Verhalten |
| --- | --- |
| Kein Profil ausgewählt | React zeigt einen Auswahlhinweis; keine Stundenplanabfrage. |
| Unzulässiger IPC-Absender | Main liefert `forbidden`; kein HTTP-Aufruf. |
| Ungültige Profil-ID oder ungültiges Datum | Main liefert `invalid-request`; kein HTTP-Aufruf. |
| Profil nicht vorhanden | API liefert `404`; kein Rapla-Aufruf. |
| Datenbankfehler beim Laden des Profils | API liefert `500`; kein Rapla-Aufruf. |
| Standort lässt keine Rapla-Kurskennung zu | API liefert `422`; kein Rapla-Aufruf. |
| Backend nicht erreichbar oder Client-Timeout | Main liefert `network` bzw. `timeout`; Preload lehnt das Promise ab und React zeigt die Fehlermeldung. |
| Erfolgreiche HTTP-Antwort mit falschem Content-Type oder ungültigen JSON-Daten | Main liefert `invalid-response`; Preload lehnt das Promise ab und React zeigt die Fehlermeldung. |

## Speicherung und Aktualisierung

- SQLite liefert in diesem Ablauf ausschließlich das Profil. Die abgerufenen Veranstaltungen werden nicht in SQLite gespeichert; ein persistenter Stundenplan-Cache ist nicht implementiert.
- Die Schaltfläche **Aktualisieren**, ein Profilwechsel und der Wechsel des Berliner Kalenderdatums lösen den Abruf erneut aus. Die sekündliche Uhraktualisierung allein löst keinen neuen Abruf aus.
- Bei einem Profil-, Datums- oder Abrufwechsel ignoriert React veraltete Antworten. Dadurch überschreiben sie keinen neueren Zustand. Ein bereits laufender HTTP-Aufruf wird durch dieses Ignorieren nicht automatisch abgebrochen.
- React bestimmt Abfragedatum und Anzeigezeiten in `Europe/Berlin`. Das Backend filtert derzeit nach dem Datum des Startzeitstempels mit dessen geliefertem Offset; es führt dabei keine zusätzliche Umrechnung nach `Europe/Berlin` aus.

## Zugehörige Dokumentation

- [[03 Lösungskonzept]]
- [[Student Dashboard HTTP API]]
- [[FE-007 Tagesstundenplan fuer ausgewaehltes Profil anzeigen]]
