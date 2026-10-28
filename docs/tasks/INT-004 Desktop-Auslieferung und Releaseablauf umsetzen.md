---
projekt: Student Dashboard
typ: Aufgabe
phase: "[[05 Iterativer Entwicklungszyklus]]"
status: Backlog
verantwortlich: []
prioritaet: Mittel
faellig:
erstellt: 2026-10-25
bereich: Integration
branch: frontend
pull_request:
tags:
  - aufgabe
  - release
---

# INT-004 Desktop-Auslieferung und Releaseablauf umsetzen

## Beschreibung

Ein vollständiges, versioniertes Desktop-Paket einschließlich Rust-API aus einem erfolgreich geprüften Main-Commit erstellen. Vorschlag für den Start: Windows x64. Plattformumfang vor Umsetzung bestätigen und genau eine verantwortliche Person festlegen. Details: [[CI-CD - Konzept#7. Paketierung und lokale Laufzeit]] und [[CI-CD - Konzept#8. Releaseablauf]].

## Fertig, wenn

- [ ] Zielplattform und Umfang der ersten Auslieferung sind vereinbart.
- [ ] Passende Rust-Binary wird mit Electron paketiert; Start, Bereitschaft, Fehlerfälle und Beenden sind behandelt.
- [ ] SQLite liegt im Benutzerverzeichnis; Neustart und nötige Migrationen sind geprüft.
- [ ] App-ID, Produktname, Version und Updatekonfiguration enthalten keine unbeabsichtigten Vorlagenwerte.
- [ ] Paketworkflow baut einen expliziten Main-Commit mit nachgewiesener erfolgreicher CI und passender Version; keine ungeprüften Branches werden veröffentlicht.
- [ ] Paketbau verwendet `--publish never`; minimale Jobrechte und endliche Artefaktaufbewahrung sind eingerichtet.
- [ ] SHA, Workflowlauf, Prüfsummen, bekannte Einschränkungen und gegebenenfalls fehlende Signierung stehen am Kandidaten.
- [ ] Andere Person hat Installation, Start mit Backend, Speicherung, Neustart und Deinstallation auf einem sauberen Zielsystem geprüft.
- [ ] Tag/Release und genau die geprüften Dateien sind nachvollziehbar zugeordnet; bestehende Release-Tags gegen Ändern/Löschen geschützt.
- [ ] Erste Veröffentlichung erfolgt bewusst nach dokumentierter Zustimmung; Tarifgrenze für Environment-Reviewer und Zugang zum privaten Release sind berücksichtigt.
- [ ] Rücknahme und Umgang mit SQLite-Datenverträglichkeit sind beschrieben.

## Abhängigkeiten

[[INT-003 Backend-CI integrieren]], lauffähige Frontend-/Backendintegration und vereinbarter Umfang eines ersten Releases. Vorhandene Aufgaben und Teil-PRs bei Bedarf verlinken. `frontend` ist der vorgesehene Integrationsbranch für Packaging und Electron-Prozesssteuerung; nötige Backendänderungen erhalten eigene abgestimmte Aufgaben.

## Nachweise

Nach Umsetzung Kandidat, Testprotokoll und Release ergänzen. Bei Erstellung dieser Aufgabe wurde kein Paket gebaut und nichts veröffentlicht.
