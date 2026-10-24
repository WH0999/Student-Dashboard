---
projekt: Student Dashboard
typ: Phase
phase: Problemstellung
reihenfolge: 2
status: Entwurf
verantwortlich:
  - Kristian
erstellt: 2026-10-23
tags:
  - projektverwaltung
  - problemstellung
---

# Problemstellung

Stundenplan, Lernmaterialien, Notizen und Abgabetermine liegen im Studienalltag häufig auf verschiedenen Plattformen. Das Student Dashboard soll diese Informationen bündeln und die tägliche Planung einschließlich der Heimfahrt vereinfachen.

## Zielgruppe & Stakeholder analysieren

Die Hauptzielgruppe sind Studierende der DHBW, die ihren Studienalltag an einem Ort organisieren möchten. Für pendelnde Studierende ist zusätzlich die Rückweg-Planung relevant. Die folgende Übersicht dient als erste Einschätzung der beteiligten Stakeholder.

| Stakeholder                          | Interessen und Erwartungen                                               | Einfluss  | Interesse |
| ------------------------------------ | ------------------------------------------------------------------------ | --------- | --------- |
| Studierende                          | Benutzerfreundlichkeit, Stundenplan, Notizen, Aufgaben, Bahnverbindungen | Mittel    | Sehr hoch |
| Entwicklungsteam                     | Technische Umsetzbarkeit, gute Architektur, erfolgreiche Projektabgabe   | Hoch      | Sehr hoch |
| Dozenten / Prüfer                    | Erfüllung der Projektanforderungen, Dokumentation, Softwarequalität      | Sehr hoch | Hoch      |
| Hochschule (DHBW)                    | Datenschutz, zuverlässige Informationen, mögliche Integration            | Mittel    | Mittel    |
| ÖPNV-Anbieter / API-Betreiber        | Einhaltung der API-Bedingungen, kontrollierte Datennutzung               | Mittel    | Gering    |
| Externe Plattformen (Moodle, GitHub) | Korrekte Verlinkung und gegebenenfalls sichere API-Nutzung               | Gering    | Gering    |
| Datenschutzbeauftragte               | DSGVO-Konformität, Schutz personenbezogener Daten                        | Hoch      | Mittel    |

## Funktionale Anforderungen sammeln

- **F1 – Stundenplan:** Veranstaltungen mit Fach, Raum, Dozent und Uhrzeit für den ausgewählten Tag anzeigen. Eine Statusanzeige zeigt die aktuell laufende Veranstaltung und die verbleibende Zeit.
- **F2 – Vorlesungs-Links:** Eigene Links zu Moodle, GitHub und weiteren Ressourcen pro Fach speichern, bearbeiten und öffnen.
- **F3 – Notizen:** Fachbezogene Notizen erstellen, bearbeiten und lokal speichern.
- **F4 – Aufgaben & Termine:** Aufgaben, Klausuren und Abgaben mit Fälligkeitsdatum verwalten; Aufgaben optional einem Fach zuordnen und als erledigt markieren.
- **F5 – Rückweg-Planung:** Nach Vorlesungsende passende Bahnverbindungen zu einem selbst festgelegten Ziel anzeigen.
- **F6 – Wetter (Could):** Aktuelles Wetter für einen festgelegten Ort kompakt neben dem Datum anzeigen.

## Nichtfunktionale Anforderungen definieren

- **Bedienbarkeit:** Eine übersichtliche Oberfläche mit verständlichen Beschriftungen und per Tastatur erreichbaren Bedienelementen.
- **Zuverlässigkeit:** API-Ausfälle verständlich anzeigen; lokal gespeicherte Notizen und Aufgaben bleiben nutzbar.
- **Datenschutz:** Persönliche Einträge lokal speichern. Externe Dienste erhalten nur die für die jeweilige Abfrage benötigten Daten.
- **Performance:** Lokal gespeicherte Inhalte sollen nach dem Öffnen der Ansicht innerhalb von zwei Sekunden erscheinen. Externe Abfragen zeigen einen Ladezustand.
- **Wartbarkeit:** Oberfläche, Datenhaltung und API-Anbindungen getrennt aufbauen, damit Änderungen überschaubar bleiben.

## Use-Cases inkl. Ausnahmen beschreiben

Alle Anwendungsfälle werden durch Studierende ausgelöst.

| Anwendungsfall | Normaler Ablauf | Alternative / Ausnahme |
| --- | --- | --- |
| Tagesplan prüfen | Tag auswählen und Veranstaltungen ansehen. | Bei einem freien Tag einen Hinweis anzeigen; bei API-Ausfall die fehlende Aktualisierung melden. |
| Ressourcen öffnen | Fach auswählen und hinterlegten Link öffnen. | Fehlt ein Link, kann er ergänzt werden; ungültige URLs werden beim Speichern abgewiesen. |
| Notizen bearbeiten | Fach auswählen, Notiz ändern und speichern. | Bei einem Speicherfehler bleibt der Text zur erneuten Speicherung erhalten. |
| Aufgabe verwalten | Titel und Fälligkeit erfassen, optional ein Fach zuordnen und später als erledigt markieren. | Leere Titel werden abgewiesen; Aufgaben ohne Fachzuordnung sind möglich; überfällige Aufgaben bleiben sichtbar. |
| Heimfahrt planen | Ziel festlegen und Verbindungen nach Vorlesungsende abrufen. | Ohne Veranstaltung eine eigene Abfahrtszeit wählen; bei fehlenden Verbindungen oder API-Ausfall einen Hinweis anzeigen. |

## Anforderungen priorisieren (Must/Should/Could)

- **Must:** Die fünf Kernfunktionen F1–F5 sowie lokale Speicherung und verständliche Fehlerbehandlung.
- **Should:** Zuletzt geladene Stundenplandaten bei API-Ausfällen mit Aktualisierungszeit anzeigen; Aufgaben nach Fälligkeit sortieren.
- **Could:** Wetteranzeige neben dem Datum (F6), Erinnerungen und Export von Notizen oder Aufgaben. Diese Erweiterungen gehören zunächst nicht zum Mindestumfang.

## Vision-Dokument erstellen

Das Student Dashboard bietet Studierenden einen zentralen Einstieg in ihren Hochschultag. Es verbindet den Stundenplan mit persönlichen Notizen, Aufgaben, Lernressourcen und der Rückweg-Planung. So sollen weniger Plattformwechsel nötig sein und wichtige Termine leichter im Blick bleiben. Bestehende Hochschulplattformen bleiben die Quelle ihrer Inhalte; das Dashboard bündelt den Zugriff und ergänzt die persönliche Organisation.

## Akzeptanzkriterien festlegen

- **F1:** Für einen ausgewählten Tag werden die gelieferten Veranstaltungen mit Fach, Raum, Dozent und Uhrzeit angezeigt; fehlende Angaben und freie Tage sind erkennbar. Die Statusanzeige zeigt unabhängig vom ausgewählten Tag die aktuell laufende Veranstaltung und aktualisiert die Restzeit automatisch. Läuft keine Veranstaltung, wird dies angezeigt; bei fehlenden aktuellen Stundenplandaten wird die fehlende Datenbasis kenntlich gemacht.
- **F2:** Ein Link lässt sich einem Fach zuordnen, bearbeiten und im Browser öffnen. Er bleibt nach einem Neustart erhalten.
- **F3:** Eine gespeicherte Notiz erscheint nach einem Neustart unverändert beim zugehörigen Fach.
- **F4:** Aufgaben lassen sich anlegen, bearbeiten, löschen und erledigen. Eine Fachzuordnung lässt sich hinzufügen, ändern und entfernen und ist in der Aufgabenübersicht sichtbar. Fälligkeit, Fachzuordnung und Erledigungsstatus bleiben nach einem Neustart erhalten.
- **F5:** Bei verfügbarem API-Angebot werden Verbindungen zum gewählten Ziel frühestens ab Vorlesungsende bzw. der eigenen Abfahrtszeit angezeigt.
- **F6 (bei Umsetzung):** Neben dem Datum erscheinen für den festgelegten Ort Temperatur und Wetterzustand. Bei fehlenden Wetterdaten wird die Nichtverfügbarkeit angezeigt; die übrigen Dashboard-Funktionen bleiben nutzbar.
- **Fehlerfälle:** Ein API-Ausfall erzeugt eine verständliche Meldung; lokal gespeicherte Notizen und Aufgaben lassen sich weiterhin öffnen und bearbeiten.
