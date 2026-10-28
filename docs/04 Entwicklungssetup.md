---
projekt: Student Dashboard
typ: Phase
phase: Entwicklungssetup
reihenfolge: 4
status: Entwurf
verantwortlich: []
erstellt: 2026-10-23
tags:
  - projektverwaltung
  - entwicklungssetup
---

# Entwicklungssetup

## Git/GitHub einrichten

[WH0999/Student-Dashboard](https://github.com/WH0999/Student-Dashboard)

Kurzer Einstieg für Julian: [[Obsidian - Einstieg für Julian]].

## Branching-Strategie definieren

Die Arbeitsweise ist in [[Zusammenarbeit mit Git und Obsidian - Konzept]] festgelegt. Die Einrichtung und die täglichen Befehle stehen in [[Zusammenarbeit mit Git und Obsidian - Anleitung]].

- Aufgaben und Projektdokumentation auf `organisation/resources` im eigenen Organisationsworktree pflegen.
- Code parallel auf `backend/main` bzw. `frontend` in getrennten Worktrees bearbeiten und über geprüfte Pull Requests nach `main` integrieren.
- Die vorhandenen dauerhaften Branches übernehmen. `backend/main` ist seit der Abstimmung am 25.10.2026 der dauerhafte Backendbranch; `backend/http` und `backend/profiles` sind bestehende Arbeitsstände, deren Integration gezielt geprüft wird.

## Issue-Board / Kanban aufsetzen

[[Todos.base]]

Aufgabenstruktur: [[Kanban Konzept]]. Bereichs- und Personenansichten werden nach der Anleitung ergänzt; Aufgabenstatus wird ausschließlich im Vault gepflegt.

## Coding Guidelines festlegen

## CI/CD vorbereiten

Konzept: [[CI-CD - Konzept]]. Konkrete GitHub-Einstellungen und Reihenfolge: [[GitHub - Branch Rules und CI-CD Walkthrough]].

1. Merge Commits als einziges Mergeverfahren verwenden und automatische Branchlöschung ausschalten.
2. `main` mit PR-Pflicht, einer Zustimmung durch die andere Person und verworfenen veralteten Zustimmungen schützen.
3. Frontend-CI über einen Code-PR einführen, erfolgreich laufen lassen und anschließend `CI gate` als aktuellen Pflichtcheck aktivieren.
4. Dauerhafte Code- und Organisationsbranches gegen Löschen und Force-Push schützen; direkte Arbeitscommits dort zulassen.
5. Mit der Backendintegration Rust-Prüfungen an dasselbe Gate anschließen.
6. Erst nach integrierter Rust-/Electron-Paketierung einen versionierten Desktop-Releaseprozess einführen.

Umsetzung und tatsächliche Abnahme bleiben eigene Aufgaben im Board. Durch die Dokumentation wurden noch keine Regeln oder Actions aktiviert.

## Definition of Done definieren

Die verbindlichen Statusübergänge und Abschlusskriterien stehen unter [[Zusammenarbeit mit Git und Obsidian - Konzept#5. Status und Definition of Done]].
