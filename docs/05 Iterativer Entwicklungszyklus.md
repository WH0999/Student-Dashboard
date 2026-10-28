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

## A – Feature auswählen & Akzeptanzkriterien prüfen

### Priorisierte Story wählen

### Anforderungen gegen Akzeptanzkriterien prüfen

## B – Implementieren

### Frontend, Backend und Datenbank integrieren

### Kernfeatures sauber umsetzen

### Technische Schulden gering halten

## C – Codequalität & Sicherheit absichern

### Clean Code & SOLID

### Sinnvolle Design Patterns

### Dependency Injection

### Code Reviews / Pull Requests

Für `main` sind eine Zustimmung durch die andere Person, gelöste Reviewdiskussionen und erfolgreiche Pflichtprüfungen vorgesehen. Neue fachliche Commits erfordern eine erneute Prüfung. Konfiguration und Einführung: [[GitHub - Branch Rules und CI-CD Walkthrough]].

### Logging & Fehlerbehandlung

### Input-Validierung

### Authentifizierung

### Rollen & Berechtigungen

### Dependency-/Vulnerability-Check

## D – Testen

### Unit-Tests

### Integrationstests

### Frontend-/Komponententests

### E2E-Tests

### Negativtests

### Grenzwerttests

### Sicherheitstests

### Testabdeckung messen

### CI-Pipeline laufen lassen

Zunächst Frontendinstallation, Linting, Typecheck und Build; mit Backendintegration zusätzlich Formatprüfung, Clippy, Rust-Tests und Build. `CI gate` wertet alle Pflichtjobs aus. Lokale und automatische Prüfergebnisse sowie verbleibende manuelle Prüfungen im PR festhalten. Details: [[CI-CD - Konzept#5. Qualitätsprüfungen]].

## E – Dokumentation aktualisieren

### README & Setup

### Architektur / ADRs

### API-Doku

### Benutzerdoku

### Testfälle & Ergebnisse

### Bekannte Einschränkungen

### Beispiele / Screenshots

## F – Review / Merge

### PR prüfen

### Qualitätsmängel beheben

### In Main integrieren

Nach erfolgreicher CI und Zustimmung mit Merge Commit integrieren. Dauerhafte Branches `frontend` und `backend/main` weiterverwenden und anschließend aus `origin/main` aktualisieren. Main-CI beobachten; ein Release setzt zusätzlich einen geprüften vollständigen Desktop-Kandidaten voraus.
