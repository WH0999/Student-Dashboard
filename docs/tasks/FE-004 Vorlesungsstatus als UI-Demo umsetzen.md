---
projekt: Student Dashboard
typ: Aufgabe
phase: "[[05 Iterativer Entwicklungszyklus]]"
status: Backlog
verantwortlich:
  - Kristian
prioritaet: Mittel
faellig:
erstellt: 2026-10-30
bereich: Frontend
branch: frontend
pull_request:
tags:
  - aufgabe
  - nachtraeglich-erfasst
  - ui
---

# FE-004 Vorlesungsstatus als UI-Demo umsetzen

## Beschreibung

Die kompakte Statusleiste oberhalb des Headers entsprechend dem UI-Plan aufbauen. Diese Aufgabe beschreibt die bereits lokal umgesetzte Darstellung mit festen Beispieldaten; die automatische Ermittlung der aktuellen Vorlesung ist ein späterer Schritt.

## Umgesetzt

- [x] LectureStatus als eigenständige Component mit eigener CSS-Datei angelegt.
- [x] Blauen Statuspunkt, Fach, Zeitspanne und verbleibende Minuten dargestellt.
- [x] Nativen Fortschrittsbalken mit aus Gesamtdauer und Restzeit berechnetem Wert ergänzt.
- [x] Zugängliche Beschriftungen und Umbruch bei wenig Platz umgesetzt.

## Noch offen bis Erledigt

- [ ] UI-Änderungen veröffentlichen und dem zuständigen Code-PR zuordnen.
- [ ] Prüfung durch die andere Person und Merge nach `main` dokumentieren.

## Nachweis

- Lokaler Commit `ae04897` auf `frontend`; auch im davon abgeleiteten Branch `codex/profile-api-integration` enthalten.
- Build einschließlich Typechecks und ESLint auf dem Gesamtstand `e4ac376` am 30.10.2026 erfolgreich. Diese Prüfung ist kein separat ausgeführter Test des historischen Einzelcommits.
- Keine veröffentlichte PR-URL und keine Abnahme durch die andere Person für diesen UI-Schritt dokumentiert.

## Beteiligung

Die erste Component wurde vom Nutzer begonnen. Codex hat Fortschrittsbalken, Beschriftungen und Styling ergänzt und die Darstellung an den bereitgestellten UI-Plan angepasst.

## Grenzen

Fach, Uhrzeiten und Restzeit sind fest hinterlegte Beispieldaten. Automatische Aktualisierung, Berechnung aus dem heutigen Stundenplan und die Zustände ohne laufende Vorlesung beziehungsweise ohne aktuelle Daten sind noch offen. Der Countdown ist kein Live-Countdown.

## Status und nächster Schritt

Die Implementierung ist lokal vorhanden und oben abgehakt. Die Karte liegt für die noch ausstehende Veröffentlichung und Abnahme im Backlog; es wird keine erneute Implementierung verlangt. Ohne veröffentlichten PR wird sie gemäß [[Zusammenarbeit mit Git und Obsidian - Konzept#5. Status und Definition of Done]] noch nicht als `Review` oder `Erledigt` geführt. Die aktuelle Bearbeitung konzentriert sich auf [[Frontend-Entwicklungsumgebung prüfen]].

