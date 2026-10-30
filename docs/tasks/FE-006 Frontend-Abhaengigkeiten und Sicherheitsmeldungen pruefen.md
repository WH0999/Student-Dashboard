---
projekt: Student Dashboard
typ: Aufgabe
phase: "[[05 Iterativer Entwicklungszyklus]]"
status: Backlog
verantwortlich:
  - Kristian
prioritaet: Hoch
faellig:
erstellt: 2026-10-30
bereich: Frontend
branch: frontend
pull_request:
tags:
  - aufgabe
  - dependencies
  - security
---

# FE-006 Frontend-Abhaengigkeiten und Sicherheitsmeldungen pruefen

## Beschreibung

Die beim erfolgreichen `npm ci` am 30.10.2026 sichtbaren Deprecation-, Audit- und Installationsskript-Warnungen gesondert prüfen. Der erfolgreiche Installationsnachweis steht in [[Frontend-Entwicklungsumgebung prüfen]]. Diese Aufgabe ist von der Profil-API-Anbindung [[FE-002 Profile ueber Electron mit Backend verbinden]] getrennt.

## Fertig, wenn

- [ ] Betroffene Pakete, Abhängigkeitswege und Bedeutung für Entwicklung, Build und Desktop-Laufzeit ermittelt.
- [ ] Kompatible Aktualisierungen und erforderliche Major-Upgrades getrennt geplant.
- [ ] Veraltete Pakete einschließlich transitiver Abhängigkeiten und die Warnung zu `allowScripts` bewertet.
- [ ] Vereinbarte Aktualisierungen gezielt umgesetzt und Änderungen an Manifest und Lockdatei geprüft.
- [ ] Anschließend Installation, Lint, Build, Clienttests und Electron-Integrationstest geprüft.
- [ ] Neuer Auditbericht dokumentiert; verbleibende Meldungen mit Begründung und Folgeschritt erfasst.
- [ ] PR, Review und Merge nach `main` dokumentiert.

## Ausgangsbefund

Lesender Abruf mit `npm audit --json` am 30.10.2026 auf `codex/profile-api-integration`, Produktstand `e4ac376`. Exitcode 1 bedeutet hier vorhandene Auditbefunde; der Registryabruf selbst war erfolgreich.

| Paket | Direkt eingebunden | Höchster gemeldeter Schweregrad |
| --- | --- | --- |
| electron | Ja | high |
| extract-zip | Nein | high |
| fast-uri | Nein | moderate |
| undici | Nein | high |
| vite | Ja | high |
| zod | Nein | high |

Die npm-Zusammenfassung zählt sechs betroffene Pakete, nicht zwingend sechs einzelne Advisories. Der Auditbericht enthält mehrere Advisories pro Paket. npm meldet für Electron eine Aktualisierung außerhalb des bisherigen Major-Bereichs; ein Upgrade wurde nicht durchgeführt und seine Kompatibilität ist noch nicht geprüft.

Zusätzliche Nutzerausgabe: Deprecation-Warnungen für `inflight`, `rimraf`, `glob`, `boolean` und `eslint`; Warnung zu Installationsskripten ohne vollständige `allowScripts`-Abdeckung, darunter Electron. Die vollständige Liste dieser Skriptwarnung wurde vom Nutzer nicht übermittelt. Es wird keine bereits durchgeführte Freigabe oder Prüfung dieser Skripte behauptet.

## Grenzen des Befunds

- Noch keine Prüfung, welche Advisory-Voraussetzungen im konkreten Dashboard erreichbar sind.
- Keine Aktualisierung durch `npm audit fix` oder `npm audit fix --force` erfolgt.
- Keine Änderungen an Paketmanifest, Lockdatei oder Skriptfreigaben in diesem Dokumentationsschritt.
- Erneute lokale Funktionsprüfungen nach `npm ci` waren erfolgreich; sie ersetzen nicht die Behebung oder Bewertung der Auditbefunde.
