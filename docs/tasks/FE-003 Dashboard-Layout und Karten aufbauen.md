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

# FE-003 Dashboard-Layout und Karten aufbauen

## Beschreibung

Das Zählergerüst durch die Dashboard-Seite mit vier eigenständigen Karten-Components ersetzen. Diese Aufgabe erfasst den am 30.10.2026 bereits lokal umgesetzten UI-Aufbau rückblickend; sie umfasst noch keine fachlichen Karteninhalte oder API-Anbindung.

## Umgesetzt

- [x] Eigenständige Components für Stundenplan, Aufgaben und Termine, Notizen sowie Heimfahrt angelegt.
- [x] DashboardPage setzt die vier Karten zusammen und bindet Statusanzeige und Header ein.
- [x] Zweispaltiges Grid, gemeinsamer Kartenstil und Seitenhintergrund eingerichtet.
- [x] Ungenutzten Demo-Counter entfernt.

## Noch offen bis Erledigt

- [ ] UI-Änderungen veröffentlichen und dem zuständigen Code-PR zuordnen.
- [ ] Prüfung durch die andere Person und Merge nach `main` dokumentieren.

## Nachweis

- Lokaler Commit `c161127` auf `frontend`; auch im davon abgeleiteten Branch `codex/profile-api-integration` enthalten.
- Build einschließlich Typechecks und ESLint auf dem Gesamtstand `e4ac376` am 30.10.2026 erfolgreich. Diese Prüfung ist kein separat ausgeführter Test des historischen Einzelcommits.
- Keine veröffentlichte PR-URL und keine Abnahme durch die andere Person für diesen UI-Schritt dokumentiert.

## Beteiligung

Grundstruktur und Aufteilung wurden vom Nutzer umgesetzt; Codex hat beraten und später die dokumentierten Lint-Korrekturen ergänzt.

## Grenzen

Die Karten enthalten bisher nur Überschriften. Stundenplan, Aufgabenverwaltung, Notizen und Heimfahrt sind dadurch noch nicht funktional umgesetzt. Die expliziten JSX-Rückgabetypen und Formatkorrekturen wurden anschließend in `6f444b5` ergänzt.

## Status und nächster Schritt

Die Implementierung ist lokal vorhanden und oben abgehakt. Die Karte liegt für die noch ausstehende Veröffentlichung und Abnahme im Backlog; es wird keine erneute Implementierung verlangt. Ohne veröffentlichten PR wird sie gemäß [[Zusammenarbeit mit Git und Obsidian - Konzept#5. Status und Definition of Done]] noch nicht als `Review` oder `Erledigt` geführt. Die aktuelle Bearbeitung konzentriert sich auf [[Frontend-Entwicklungsumgebung prüfen]].

