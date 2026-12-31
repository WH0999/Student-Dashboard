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

Der folgende Ablauf wird bei jeder neuen Entwicklungsaufgabe wiederholt.

## A – Feature auswählen & Akzeptanzkriterien prüfen

### Priorisierte Story wählen

- Nächste eigene Aufgabe mit Status `Bereit` aus [[Todos.base|Kanban]] auswählen.
- Must-Anforderungen und technische Abhängigkeiten zuerst bearbeiten.
- Organisationsbranch und Arbeitsbranch aktualisieren.
- Aufgabe auf `In Arbeit` setzen.

### Anforderungen gegen Akzeptanzkriterien prüfen

- Ziel, Anforderungsbezug und erwartetes Verhalten klären.
- Hauptablauf, Alternativen und Fehlerfälle berücksichtigen.
- Bei Bedarf Teilaufgaben für Frontend, Backend und Integration anlegen.
- Anforderungen und Kriterien: [[Fachdokumente/Anforderungen|Anforderungskatalog]].

## B – Implementieren

### Frontend, Backend und Datenbank integrieren

- Im zuständigen Arbeitsbranch entwickeln.
- Schnittstellen und Datenmodelle vor der Integration abstimmen.
- Zusammenspiel der Komponenten prüfen. Beim Profilwechsel darauf achten, dass Daten und Antworten dem richtigen Profil zugeordnet werden.

### Kernfeatures sauber umsetzen

- Funktion in kleinen, nachvollziehbaren Schritten entwickeln.
- Ladezustände, leere Ergebnisse und Fehlerbehandlung berücksichtigen.

### Technische Schulden gering halten

- Keine unnötigen Abstraktionen oder fachfremden Änderungen.
- Bekannte technische Probleme als Folgeaufgaben erfassen und priorisieren.

## C – Codequalität & Sicherheit absichern

### Clean Code & SOLID

- Verständliche Namen, kurze Funktionen und klare Verantwortlichkeiten.
- [[04 Entwicklungssetup#Coding Guidelines festlegen|Coding Guidelines]] einhalten.

### Sinnvolle Design Patterns

- Design Patterns nur dort einsetzen, wo sie den Aufbau tatsächlich vereinfachen.
- Beispiel: externe Datenquellen über Adapter anbinden.

### Dependency Injection

- Abhängigkeiten wie Datenbank und API-Client kontrolliert an die benötigten Komponenten übergeben.
- Externe Dienste für Tests durch kontrollierte Antworten ersetzen können.

### Code Reviews / Pull Requests

- Änderungen durch die andere Person prüfen lassen.
- Verständlichkeit, Fehlerbehandlung, Sicherheit und Erfüllung der Akzeptanzkriterien berücksichtigen.

### Logging & Fehlerbehandlung

- Fehler nachvollziehbar protokollieren und verständlich anzeigen.
- Keine Zugangsdaten oder Inhalte persönlicher Notizen in Logs speichern.
- Bei Speicherfehlern eingegebene Daten erhalten.

### Input-Validierung

- Eingaben im Frontend und unabhängig davon im Backend validieren.
- Pflichtfelder, IDs, Datumsangaben, Größenlimits und Profil-/Fachzuordnungen prüfen.
- SQL-Parameter binden, URLs vor dem Öffnen prüfen und Markdown sicher darstellen.
- Electron-IPC absichern und privilegierte Funktionen kapseln.

### Authentifizierung

- Kein zentrales Benutzerkonto für die lokale Desktop-Anwendung vorsehen.
- Lokale API auf Loopback beschränken.
- Vor Auslieferung entscheiden, ob ein temporäres Token zur Absicherung gegen andere lokale Prozesse erforderlich ist. Loopback und CORS allein ersetzen keine Authentifizierung.

### Rollen & Berechtigungen

- Lokale Profile trennen die persönlichen Einträge und Kurszuordnungen.
- Profile sind keine Benutzerkonten und bieten allein keinen Zugriffsschutz zwischen Personen.
- Dateiberechtigungen des Betriebssystems berücksichtigen. Keine zusätzlichen Produktrollen ohne entsprechenden Bedarf einführen.

### Dependency-/Vulnerability-Check

- Abhängigkeiten mit Dependabot und geeigneten Schwachstellenscans prüfen.
- Sicherheitsrelevante Updates bewerten und vor der Auslieferung kritische Probleme beheben.

## D – Testen

Die einzelnen Testfälle und deren Nachweise werden im [[Fachdokumente/Testverfahren|Testverfahren]] geführt.

### Unit-Tests

- Einzelne Funktionen und fachliche Berechnungen prüfen.

### Integrationstests

- Zusammenspiel von Backend, API und Datenbank mit isolierten Testdaten prüfen.

### Frontend-/Komponententests

- Oberfläche, Zustände und Benutzereingaben unabhängig testen.

### E2E-Tests

- Vollständige Nutzerabläufe durch die Desktop-Anwendung prüfen.

### Negativtests

- Ungültige Eingaben, fehlende Einträge und Ausfälle externer Dienste prüfen.

### Grenzwerttests

- Verhalten unterhalb, am und oberhalb definierter Grenzen prüfen.

### Sicherheitstests

- Eingabevalidierung, SQL-Zugriffe, externe Links, Markdown und lokale Schnittstelle prüfen.

### Testabdeckung messen

- Testabdeckung für Frontend und Backend messen. Messwerkzeug und Zielwert gemeinsam festlegen.
- Fehlende Tests für kritische Anforderungen und Fehlerfälle ergänzen.

### CI-Pipeline laufen lassen

- Passende lokale Prüfungen ausführen.
- Automatisierte Pipeline vollständig durchlaufen lassen.
- Ergebnisse, geprüften Commit und offene Fehler dokumentieren.

## E – Dokumentation aktualisieren

### README & Setup

- Geänderte Installations-, Start- und Prüfbefehle aktualisieren.

### Architektur / ADRs

- Relevante Architekturentscheidungen mit Begründung und Folgen dokumentieren.

### API-Doku

- Endpunkte, Datenmodelle und Antworten bei Schnittstellenänderungen nachführen.

### Benutzerdoku

- Neue oder geänderte Bedienabläufe beschreiben.

### Testfälle & Ergebnisse

- Testfälle und deren Ergebnisse mit den Anforderungen verknüpfen.

### Bekannte Einschränkungen

- Offene Fehler und technische Schulden mit Folgeaufgaben erfassen.

### Beispiele / Screenshots

- Sinnvolle Beispiele und Screenshots ergänzen.
- Wireframes als Entwurf kennzeichnen und keine persönlichen Daten abbilden.

## F – Review / Merge

### PR prüfen

- Pull Request nach Main mit Beschreibung der Änderung, Aufgabenbezug und Testergebnissen erstellen.
- Aufgabe auf `Review` setzen.
- Zustimmung der anderen Person und erfolgreiches CI-Gate abwarten.

### Qualitätsmängel beheben

- Reviewhinweise bearbeiten und offene Diskussionen lösen.
- Betroffene Tests und CI erneut ausführen. Zustimmung nach Änderungen erneut einholen.

### In Main integrieren

- Pull Request per Merge Commit integrieren.
- Main-CI kontrollieren und Fehler bei Bedarf korrigieren.
- Aufgabe nach erfolgreicher Abnahme auf `Erledigt` setzen.
- Arbeitsbranches vor der nächsten Aufgabe mit Main abgleichen.

Status und Abschlusskriterien: [[Git und Obsidian#5. Status und Definition of Done]].
