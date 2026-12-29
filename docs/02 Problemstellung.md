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

**Abgleich am 29.10.2026:** Die Anforderungen beschreiben den Sollumfang der lokalen Desktop-Anwendung. Grundlage des Implementierungsstands ist `main` = `b11b312`; eine vorhandene API bedeutet noch keine vollständig nutzbare Dashboard-Funktion. Verbindliche Rahmenbedingungen und Rollen stehen in [[01 Projektstart]], technische Grenzen und offene Verträge in [[03 Lösungskonzept]].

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

Die Tabelle bewertet Interessen; sie belegt keine bereits erfolgte Einbindung oder formale Freigabe dieser Stellen. Nutzer handeln innerhalb ihres lokalen Betriebssystemkontos. Lokale Profile unterscheiden Kurs und persönliche Einträge, aber keine authentifizierten Personen oder Produktrollen. Einrichtung und Auswahl eines Profils sind Voraussetzung der profilbezogenen Abläufe; ein zentraler Login gehört bislang nicht zum Scope.

## Funktionale Anforderungen sammeln

- **F1 – Stundenplan:** Veranstaltungen mit Fach, Raum, Dozent und Uhrzeit für den ausgewählten Tag anzeigen. Eine Statusanzeige zeigt die aktuell laufende Veranstaltung und die verbleibende Zeit.
- **F2 – Vorlesungs-Links:** Eigene Links zu Moodle, GitHub und weiteren Ressourcen pro Fach speichern, bearbeiten und öffnen.
- **F3 – Notizen:** Fachbezogene Notizen erstellen, bearbeiten und lokal speichern.
- **F4 – Aufgaben & Termine:** Aufgaben, Klausuren und Abgaben mit Fälligkeitsdatum verwalten; Aufgaben optional einem Fach zuordnen und als erledigt markieren.
- **F5 – Rückweg-Planung:** Nach Vorlesungsende passende Bahnverbindungen zu einem selbst festgelegten Ziel anzeigen.
- **F6 – Wetter (Could):** Aktuelles Wetter für einen festgelegten Ort kompakt neben dem Datum anzeigen.

### Abgleich mit dem vorhandenen Produktstand

| Anforderung | Vorhanden | Noch offen bis zur fachlichen Abnahme |
| --- | --- | --- |
| Profilvoraussetzung | Profil-API mit SQLite-Speicherung, Kursnormalisierung und Tests | Bedienbare Einrichtung/Auswahl; Anbindung der Oberfläche |
| F1 – Stundenplan | Rapla-Abruf, Tages-/ISO-Wochenrouten und Logiktests | Dashboard-Anzeige und Restzeit; erfolgreiche Anbieterintegration kontrolliert testen; kein persistenter Cache |
| F2 – Links | Profil-/fachbezogene Link-API, Speicherung und Tests | Oberfläche, vollständige URL-Prüfung, sicheres Öffnen und Neustartabnahme |
| F3 – Notizen | Eine Markdown-Notiz je Profil/Fach, API, Speicherung und Tests | Editor, Schutz ungespeicherter Eingaben, sichere Darstellung, Offline-/Neustartabnahme |
| F4 – Aufgaben & Termine | Keine entsprechende Tabelle oder API im aktuellen Main-Stand | Datenmodell, API, Oberfläche und Tests |
| F5 – Rückweg | Heimathaltestellen-ID als Profilfeld gespeichert | Bahn-Anbieter, Abfragen, Oberfläche und Tests; Profilfeld allein liefert keine Verbindung |
| F6 – Wetter | Nicht implementiert | Nur bei Aufnahme der Could-Erweiterung planen |

Keines der fünf Must-Features ist damit bereits als vollständiger Desktopablauf abgenommen. Setup und CI sind dagegen mit INT-002, INT-003 und ORG-001 abgeschlossen; Nachweise in [[04 Entwicklungssetup]].

## Nichtfunktionale Anforderungen definieren

- **NF1 - Bedienbarkeit:** Eine übersichtliche Oberfläche mit verständlichen Beschriftungen und per Tastatur erreichbaren Bedienelementen.
- **NF2 - Zuverlässigkeit:** API-Ausfälle verständlich anzeigen; lokal gespeicherte Notizen und Aufgaben bleiben nutzbar.
- **NF3 - Datenschutz:** Persönliche Einträge lokal speichern. Externe Dienste erhalten nur die für die jeweilige Abfrage benötigten Daten.
- **NF4 - Performance:** Lokal gespeicherte Inhalte sollen nach dem Öffnen der Ansicht innerhalb von zwei Sekunden erscheinen. Externe Abfragen zeigen einen Ladezustand.
- **NF5 - Wartbarkeit:** Oberfläche, Datenhaltung und API-Anbindungen getrennt aufbauen, damit Änderungen überschaubar bleiben.

Diese Punkte sind Abnahmeanforderungen, keine bereits gemessenen Ergebnisse. Die Zwei-Sekunden-Vorgabe gilt für lokal gespeicherte Inhalte; Testsystem, Datenmenge, Messbeginn beim Öffnen der Ansicht und Ergebnis werden bei der Prüfung protokolliert. Eine belastbare Messumgebung ist noch festzulegen. Externe Antwortzeiten werden getrennt bewertet und dürfen nicht das lokale Bearbeiten blockieren.

Barrierefreiheit wird anhand der konkreten Kriterien in [[03 Lösungskonzept#Barrierefreiheit berücksichtigen]] geprüft. Sicherheitsanforderungen umfassen geprüfte Eingaben, gebundene SQL-Werte, sichere externe Links/Markdown-Darstellung und sparsame Datenweitergabe. Vollständige lokale Offline-Nutzbarkeit ist noch nicht nachgewiesen: insbesondere Fachauswahl und -synchronisation hängen derzeit von Rapla ab. Verbindungsweg und zusätzliche Absicherung der lokalen API bleiben offene technische Entscheidungen; Details in [[05 Iterativer Entwicklungszyklus]].

## Use-Cases inkl. Ausnahmen beschreiben

Alle Anwendungsfälle werden durch Studierende ausgelöst. Gemeinsame Vorbedingungen sind eine gestartete Desktop-Anwendung und ein ausgewähltes lokales Profil. Fachbezogene Abläufe benötigen ein zugehöriges Fach; aktuelle externe Daten eine Internetverbindung und einen erreichbaren Anbieter. Die folgende Übersicht wird durch die konkreten Abläufe darunter präzisiert.

| Anwendungsfall | Normaler Ablauf | Alternative / Ausnahme |
| --- | --- | --- |
| Tagesplan prüfen | Tag auswählen und Veranstaltungen ansehen. | Bei einem freien Tag einen Hinweis anzeigen; bei API-Ausfall die fehlende Aktualisierung melden. |
| Ressourcen öffnen | Fach auswählen und hinterlegten Link öffnen. | Fehlt ein Link, kann er ergänzt werden; ungültige URLs werden beim Speichern abgewiesen. |
| Notizen bearbeiten | Fach auswählen, Notiz ändern und speichern. | Bei einem Speicherfehler bleibt der Text zur erneuten Speicherung erhalten. |
| Aufgabe verwalten | Titel und Fälligkeit erfassen, optional ein Fach zuordnen und später als erledigt markieren. | Leere Titel werden abgewiesen; Aufgaben ohne Fachzuordnung sind möglich; überfällige Aufgaben bleiben sichtbar. |
| Heimfahrt planen | Ziel festlegen und Verbindungen nach Vorlesungsende abrufen. | Ohne Veranstaltung eine eigene Abfahrtszeit wählen; bei fehlenden Verbindungen oder API-Ausfall einen Hinweis anzeigen. |

### UC1 – Tagesplan prüfen (F1)

**Ziel:** Veranstaltungen des gewählten Tages sehen und die aktuell laufende Veranstaltung unabhängig davon erkennen.

**Hauptablauf:** Tag auswählen → Stundenplan für den Profilkurs laden → Fach, Räume, Dozent und Zeiten anzeigen → aktuelle Veranstaltung aus dem heutigen Plan bestimmen und Restzeit fortlaufend aktualisieren.

**Alternativen und Ausnahmen:** Ein freier Tag zeigt einen Leerhinweis; fehlende Räume/Dozenten werden als fehlende Angaben dargestellt. Läuft derzeit keine Veranstaltung, zeigt die Statusanzeige dies unabhängig vom gewählten Tag. Bei Anbieterfehler bleibt der Fehler sichtbar und darf nicht als freier Tag erscheinen. Ohne aktuelle Daten kann die Restzeit nicht zuverlässig ermittelt werden. Ein optionaler Cache muss Alter und fehlende Aktualität erkennbar machen.

**Ergebnis:** Der angezeigte Tag ist eindeutig, aktuelle Statusinformationen beruhen auf dem heutigen Plan. Umgang mit zeitlich überlappenden Veranstaltungen und Auswahl ihrer Statusanzeige ist noch abzustimmen.

### UC2 – Ressourcen verwalten und öffnen (F2)

**Ziel:** Einen Link beim passenden Fach wiederfinden und sicher öffnen.

**Hauptablauf:** Fach auswählen → Linktitel und HTTP-/HTTPS-URL erfassen → Eingaben prüfen und speichern → gespeicherten Link anzeigen → im externen Browser öffnen. Bearbeiten ersetzt Titel und URL; Löschen entfernt den gewählten Link.

**Alternativen und Ausnahmen:** Ohne Links kann ein erster Link angelegt werden. Leere Titel, unzulässige oder ungültige URLs werden mit Hinweis abgewiesen. Bei Speicherfehler bleiben Eingaben erhalten; nach einem Profil-/Kurswechsel werden veraltete Fachzuordnungen nicht stillschweigend wiederverwendet. Die aktuelle Backend-Präfixprüfung erfüllt die vollständige URL-Anforderung noch nicht.

**Ergebnis:** Erfolgreich gespeicherte Änderungen bleiben nach Neustart beim richtigen Profil/Fach erhalten; fremde Schemas werden nicht geöffnet.

### UC3 – Notizen bearbeiten (F3)

**Ziel:** Persönliche fachbezogene Inhalte dauerhaft ablegen.

**Hauptablauf:** Fach auswählen → vorhandene Notiz oder leeren Editor öffnen → Text bearbeiten → speichern → erfolgreichen Speicherzustand anzeigen → nach erneutem Öffnen denselben Inhalt laden. Pro Profil/Fach gibt es eine Notiz.

**Alternativen und Ausnahmen:** Bei Speicherfehler bleibt der Text erhalten und kann erneut gespeichert werden. Ein leeres Dokument ist zulässig und nicht automatisch gelöscht. Vor Profil-/Fachwechsel dürfen ungespeicherte Änderungen nicht unbemerkt verloren gehen; genaue Speicherauslösung und Wechselrückfrage sind noch als UX-Entscheidung festzulegen. Größenüberschreitung wird verständlich gemeldet. Markdown wird ohne ausführbare Inhalte dargestellt.

**Ergebnis:** Bestätigte Inhalte sind dauerhaft dem Profil/Fach zugeordnet; fehlgeschlagene Speicherung wird nicht als erfolgreich angezeigt.

### UC4 – Aufgabe oder Termin verwalten (F4)

**Ziel:** Fällige und überfällige Arbeit mit optionalem Fachbezug im Blick behalten.

**Hauptablauf:** Titel und Fälligkeit erfassen → optional Fach wählen → speichern → Aufgabe anzeigen → Angaben bearbeiten, erledigen oder löschen. Eine Fachzuordnung kann später ergänzt, geändert oder entfernt werden.

**Alternativen und Ausnahmen:** Leere Titel und ungültige Fälligkeiten werden abgewiesen. Ohne Fach bleibt die Aufgabe gültig; eine gültige vergangene Fälligkeit wird als überfällig angezeigt. Bei Speicherfehler bleiben Eingaben bestehen. Die technische Behandlung beim späteren Löschen eines referenzierten Fachs ist vor dem Datenmodell festzulegen; es dürfen keine ungültigen Verweise entstehen.

**Ergebnis:** Titel, Fälligkeit, optionale Fachzuordnung und Erledigungsstatus bleiben nach Neustart erhalten. Klausur/Abgabe können im Titel bezeichnet werden; ein eigenes Pflichtfeld für Terminarten wird damit nicht neu eingeführt.

### UC5 – Heimfahrt planen (F5)

**Ziel:** Passende Rückverbindungen ab einer geeigneten Abfahrtszeit finden.

**Hauptablauf:** Start und Ziel festlegen → gewünschtes Vorlesungsende als früheste Abfahrt übernehmen → Verbindungen beim Anbieter abfragen → Abfahrts-/Ankunftszeiten und Umstiege anzeigen.

**Alternativen und Ausnahmen:** An vorlesungsfreien Tagen oder bei eigener Planung Abfahrtszeit manuell wählen. Unvollständige Haltestellenangaben vor der Abfrage erläutern. „Keine Verbindung gefunden“ von Anbieterfehler und fehlender Internetverbindung unterscheiden; lokale Funktionen bleiben erreichbar. Wegzeit von der Hochschule zur Haltestelle, Berücksichtigung von Verspätungen und Aktualisierungsintervall sind mit dem konkreten Anbieter noch festzulegen.

**Ergebnis:** Ergebnisse starten frühestens zur gewählten Zeit und beziehen sich erkennbar auf Start/Ziel. Es erfolgt keine Fahrkartenbuchung.

## Anforderungen priorisieren (Must/Should/Could)

- **Must:** Die fünf Kernfunktionen F1–F5 sowie lokale Speicherung und verständliche Fehlerbehandlung.
- **Should:** Zuletzt geladene Stundenplandaten bei API-Ausfällen mit Aktualisierungszeit anzeigen; Aufgaben nach Fälligkeit sortieren.
- **Could:** Wetteranzeige neben dem Datum (F6), Erinnerungen und Export von Notizen oder Aufgaben. Diese Erweiterungen gehören zunächst nicht zum Mindestumfang.

Innerhalb des Must-Umfangs beschreibt [[03 Lösungskonzept#Aufwand, Meilensteine & Projektplan schätzen]] die technische Reihenfolge: zuerst vorhandene Backendfunktionen mit der Oberfläche verbinden, dann fehlende Aufgaben- und Rückwegfunktionen vervollständigen. Niedriger technischer Reifegrad reduziert keine Anforderungspriorität. Sollte der Zeitrahmen nicht reichen, wird eine Scope-Änderung gemeinsam beschlossen und hier dokumentiert; das offene Stundenbudget erlaubt noch keine belastbare Zusage.

Die fachlichen Must/Should/Could-Stufen sind von `prioritaet: Hoch/Mittel/Niedrig` einzelner Kanban-Aufgaben zu unterscheiden. Eine technische Vorarbeit kann hoch priorisiert sein, ohne eine zusätzliche Produktfunktion zu begründen.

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

### Ergänzende Abnahmefälle

| Bezug | Konkrete Prüfung und erwartetes Ergebnis |
| --- | --- |
| Profilvoraussetzung | Profil anlegen/ändern, Anwendung neu starten und Profil wieder auswählen; Kurs und Heimathaltestellen-ID bleiben erhalten. Ein Profilwechsel vermischt keine lokalen Einträge |
| F1 | Freien Tag, fehlende optionale Angaben, ungültiges Datum sowie Tages-/Zeitzonenwechsel prüfen; für die Statusanzeige heutigen Plan und Uhrzeit verwenden. Überlappungsregel vor endgültiger Abnahme festlegen |
| F2 | Anlegen, Ändern und Löschen mit Neustart prüfen; nach Löschen bleibt der Link entfernt. Ungültige URLs und nicht erlaubte Schemas werden weder gespeichert noch geöffnet; Fehler erhalten die Eingabe |
| F3 | Leere und mehrzeilige Notiz sowie Unicode speichern/erneut öffnen; Löschen getrennt vom leeren Inhalt prüfen. Speicherfehler, Profilwechsel und Größenlimit verursachen keinen unbemerkten Textverlust |
| F4 | Ohne Fach anlegen, Fach ergänzen/ändern/entfernen, Fälligkeit bearbeiten, erledigen und löschen; Neustart bestätigt jede erfolgreiche Änderung. Leere Titel/ungültige Daten werden abgewiesen, überfällige Einträge bleiben erkennbar |
| F5 | Vorlesungsende und eigene Abfahrtszeit mit kontrollierten Anbieterdaten prüfen; keine frühere Verbindung anzeigen. Leere Ergebnisse und Fehler unterscheiden; Zusatzregeln vor Abnahme abstimmen |
| Offline | Bei nicht erreichbarem Rapla-/Bahndienst bereits lokale Einträge öffnen, ändern und speichern; fehlende aktuelle externe Daten verständlich kennzeichnen. Dieser vollständige Ablauf ist noch nicht nachgewiesen |
| Bedienbarkeit / Performance | Kernfunktionen per Tastatur, bei 200 % Vergrößerung und in beiden Farbmodi prüfen; Kontraste messen, Screenreader-Durchlauf sowie lokale Ladezeit mit dokumentiertem Testaufbau protokollieren |

Die Ausführung wird pro Aufgabe mit geprüftem Commit, Schritten, Soll-/Ist-Ergebnis und offenen Abweichungen nach [[05 Iterativer Entwicklungszyklus]] dokumentiert. Vorhandene automatische Backendtests decken nur einen Teil dieser Fälle ab. UI-, Offline-, Neustart- und Auslieferungsabnahmen bleiben bis zum tatsächlichen Nachweis offen.
