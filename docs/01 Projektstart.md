---
projekt: Student Dashboard
typ: Phase
phase: Projektstart
reihenfolge: 1
status: Entwurf
verantwortlich:
  - Kristian
erstellt: 2026-10-23
tags:
  - projektverwaltung
  - projektstart
---

# Projektstart

Das Student Dashboard soll die wichtigsten Informationen und persönlichen Einträge für den Studienalltag an einem Ort zusammenführen.

**Abgleich am 29.10.2026:** Produktcode auf `main` = `b11b312`, Dokumentation auf `organisation/resources`. Die folgenden Ziele beschreiben den geplanten Gesamtumfang; sie sind noch nicht vollständig umgesetzt. Backendgrundlage und CI sind vorhanden, das Frontend ist bislang ein Gerüst. Die neueren Nachweise zu Profil und Tagesplan sind in [[Projektübersicht]] verlinkt. Architektur und offene Integrationsentscheidungen stehen in [[03 Lösungskonzept]].

## Team abstimmen

- **Kristian Kleinschmidt**
- **Julian Mennenöh**

## Scope eingrenzen

Das Produkt ist eine lokale Desktop-Anwendung mit React, TypeScript und Electron, einer lokalen Rust-API sowie SQLite. Persönliche Einträge sollen lokal gespeichert werden; aktuelle Stundenplan- und Verbindungsdaten kommen von externen Diensten. Ein eigener zentraler Produktserver ist im bisherigen Umfang nicht vorgesehen.

- **Stundenplan:** Übersicht über die Lehrveranstaltungen
- **Vorlesungs-Links:** Zugriff auf fachbezogene Lernressourcen
- **Rückweg-Planung:** Bahnverbindungen für die Heimfahrt
- **Notizen:** Eigene Einträge zu den Fächern
- **Aufgaben & Termine:** Verwaltung von Aufgaben und Fristen

**Vorgeschlagene Abgrenzung:** Das Dashboard ergänzt bestehende Hochschulplattformen. Eine eigene Lernplattform, die Bearbeitung von Moodle-Inhalten und die Buchung von Fahrkarten sind **nicht** Teil des Projekts.

Die konkreten Anforderungen stehen in [[Fachdokumente/Anforderungen|Anforderungen]].

Wetter, Erinnerungen und Export bleiben optionale Erweiterungen. Mehrbenutzerbetrieb über einen zentralen Server, Cloud-Synchronisation und Benutzerkonten sind bislang nicht eingeplant. Lokale Profile organisieren Kurs und persönliche Einträge; sie sind keine Anmeldung. Änderungen am Must-Umfang oder an der Betriebsarchitektur werden gemeinsam beschlossen und in Anforderungen sowie Konzept nachgeführt.

## Rollen verteilen

Beide Teammitglieder übernehmen Entwicklung, Tests und Dokumentation. Für jede Aufgabe wird im Kanban-Board eine verantwortliche Person festgelegt; die andere prüft das Ergebnis. Architektur- und Scope-Entscheidungen werden gemeinsam getroffen.

Die konkreten Verantwortlichkeiten stehen unter `docs/tasks/`; aus dem Branchbestand wird keine dauerhafte persönliche Backend-/Frontendrolle abgeleitet. Bei einem Feature über beide Komponenten werden abgestimmte Teilaufgaben und eine gemeinsame Integrationsabnahme vorgesehen. Status und Definition of Done: [[Git und Obsidian#5. Status und Definition of Done]].

## Zielnote & Erfolgskriterien festlegen

Angestrebt ist die Bewertung **„sehr gut“**. Maßstab sind die Kriterien und Gewichtungen in [[Bewertungsmatrix]]. Die überprüfbaren Kriterien für die Funktionen stehen in [[Fachdokumente/Anforderungen|Anforderungen]].

Als Projektabschluss gilt ein nachweislich nutzbarer Must-Umfang F1–F5 mit lokalen Daten, verständlichen Fehlerzuständen und geprüfter Speicherung nach Neustart. Hinzu kommen passende Tests, dokumentierte Sicherheits- und Bedienbarkeitsprüfungen, Review durch die andere Person und eine nachvollziehbare Desktop-Auslieferung. Ein grüner CI-Lauf allein erfüllt diese Erfolgskriterien nicht. Die Bewertung bleibt Sache der Prüfer; eine bestimmte Note oder vollständige Testabdeckung wird nicht als erreicht behauptet.

## Terminrahmen und offene Rahmenbedingungen

Die Abgabe wird derzeit grob für **Mitte Dezember 2026** zum Semesterende erwartet. Das verbindliche Datum und die verfügbaren Arbeitsstunden sind noch offen. Tatsächlich sind keine Ausgaben geplant; für eine mögliche fiktive Kostenplanung wird die Desktop-Auslieferung betrachtet, während die Hostingvorgabe noch geklärt wird. Meilensteine, Schätzgrundlagen, Risiken und Kostenpositionen stehen in [[03 Lösungskonzept]]. Diese offenen Angaben werden vor einer verbindlichen Termin- oder Budgetzusage ergänzt.

## Tools festlegen

- **Versionsverwaltung:** Git und GitHub
- **Entwicklungsumgebung:** VS Code
- **Dokumentation & Aufgabenplanung:** Obsidian mit Kanban-Übersicht

Der vorhandene Tech-Stack und die geplanten Erweiterungen sind in [[03 Lösungskonzept]] festgehalten. Die Einrichtung, abgeschlossene CI und Regeln für die Zusammenarbeit stehen in [[04 Entwicklungssetup]]. Den wiederholbaren Ablauf pro Aufgabe beschreibt [[05 Iterativer Entwicklungszyklus]]. Alle Phasendokumente bleiben bis zur fachlichen Prüfung durch die andere Person Entwurf.
