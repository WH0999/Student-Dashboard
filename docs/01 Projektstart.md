---
projekt: Student Dashboard
phase: Projektstart
status: Entwurf
erstellt: 2026-10-23
tags:
  - projektverwaltung
  - projektstart
---

# Projektstart

Diese Notiz bündelt die Informationen und Entscheidungen für den ersten Schritt unseres Ablaufs. Wir klären hier die Zusammenarbeit und den Rahmen des Projekts. Die detaillierten Anforderungen folgen im nächsten Schritt „Problemstellung“.

> **Arbeitsstand:** Angaben aus dem Repository und bereits getroffene Entscheidungen sind als solche bezeichnet. Vorschläge sind noch abzustimmen. „Offen“ bedeutet, dass uns eine Angabe oder Entscheidung fehlt.

## 1. Grundlage und aktueller Stand

| Punkt | Stand | Grundlage |
| --- | --- | --- |
| Projektname | Student Dashboard | README |
| Projektidee | Ein zentrales Dashboard für Studierende, das Informationen und Aufgaben des Studienalltags zusammenführt. | README |
| Projektkontext | Software-Engineering-Projekt mit iterativem Ablauf und Bewertung anhand einer Bewertungsmatrix. Die konkreten Vorgaben sind noch zu hinterlegen. | Fließdiagramm |
| Team | Kristian Kleinschmidt und Julian Mennenöh; aktuelle Zusammensetzung noch bestätigen. | README |
| Verwaltung | `docs` wird direkt als Obsidian-Vault verwendet. | Im Chat entschieden; Vault auf GitHub vorhanden |
| Organisationsbranch | `organisation/resources` | Auf GitHub vorhanden |
| Technischer Ausgangspunkt | Electron-Grundgerüst mit React, TypeScript und Vite; die Dashboard-Seite enthält bisher einen Beispielzähler. | Vorhandener Code |
| Technische Planung | Rust, SQLite sowie dhbw.app und eine Bahn-API werden in der README genannt. Ihre Verwendung ist noch zu bestätigen. | README |

Quellen:

- [Repository und README](https://github.com/WH0999/Student-Dashboard)
- [Stand der Organisation auf GitHub](https://github.com/WH0999/Student-Dashboard/tree/organisation/resources)
- Ablauf im Vault: [[Fließdiagramm.jpeg]]

![[Fließdiagramm.jpeg]]

## 2. Team abstimmen

Ziel ist ein gemeinsames Verständnis davon, was wir erreichen wollen und wie wir zusammenarbeiten.

| Abstimmung | Ergebnis |
| --- | --- |
| Wer gehört verbindlich zum Team? | Offen; laut README Kristian und Julian |
| Was erwarten wir jeweils vom Projekt? | Offen |
| Wie viel Zeit kann jede Person pro Woche einbringen? | Offen |
| Welche Vorkenntnisse und Lernziele bringen wir mit? | Offen |
| Welche festen Termine oder Abwesenheiten müssen wir berücksichtigen? | Offen |
| Wann und wie oft stimmen wir uns ab? | Offen |
| Welchen Kanal nutzen wir für kurzfristige Absprachen? | Offen |
| Wie entscheiden wir bei unterschiedlichen Vorschlägen? | Offen |
| Wie gehen wir mit Blockaden oder Verzögerungen um? | Offen |

**Vorschlag für die Zusammenarbeit:** Wir halten Ergebnisse und Entscheidungen im Vault fest. Bei einer Abstimmung besprechen wir den aktuellen Stand, offene Fragen und die nächsten Aufgaben. Jede vereinbarte Aufgabe erhält eine verantwortliche Person. Wie wir Aufgaben technisch verwalten, legen wir beim Entwicklungssetup genauer fest.

## 3. Scope eingrenzen

### Projektziel

**Aus der README:** Studierenden einen strukturierten, personalisierbaren Überblick über den Studienalltag bieten und den Zugriff auf relevante Informationen vereinfachen.

**Offen:** Welche konkrete Alltagssituation soll unsere erste nutzbare Version zuverlässig unterstützen?

### Bisher genannte Funktionsideen

Diese Liste beschreibt den bisherigen Ideenstand. Sie ist noch kein beschlossener Umfang und keine Priorisierung.

| Bereich | Idee aus der README | Entscheidung beim Projektstart |
| --- | --- | --- |
| Stundenplan | Fach, Raum, Dozent und Uhrzeit anzeigen | Aufnahme in den groben Umfang offen |
| Vorlesungslinks | Schnellzugriff auf Moodle, GitHub und weitere Ressourcen | Aufnahme in den groben Umfang offen |
| Rückweg | Bahnverbindungen nach Vorlesungsende anzeigen | Aufnahme in den groben Umfang offen |
| Notizen | Fachbezogene Notizen je Veranstaltung | Aufnahme in den groben Umfang offen |
| Aufgaben und Termine | Klausuren, Abgaben und Fristen überblicken | Aufnahme in den groben Umfang offen |

### Grenzen der ersten Version

| Frage | Entscheidung |
| --- | --- |
| Für welche Studierenden bzw. welchen Studiengang entwickeln wir zuerst? | Offen; genaue Zielgruppenanalyse folgt in „Problemstellung“ |
| Welche der genannten Bereiche gehören grundsätzlich zur ersten Version? | Offen |
| Welche Funktionen schließen wir für diese Version ausdrücklich aus? | Offen |
| Welche Betriebssysteme müssen wir unterstützen? | Offen; Electron-Grundgerüst vorhanden |
| Soll die Anwendung auf einem Gerät lokal nutzbar sein? | Offen |
| Brauchen wir Anmeldung, Synchronisation oder Mehrbenutzerbetrieb? | Offen; Authentifizierung steht bisher nur als Roadmap-Idee in der README |
| Welche externen Datenquellen sind erforderlich? | Offen; Verfügbarkeit und Zugang prüfen |
| Welche Vorgaben kommen von Lehrveranstaltung oder Betreuung? | Offen |

**Vorschlag:** Wir wählen einen kleinen, zusammenhängenden Umfang, den wir vollständig umsetzen, testen und dokumentieren können. Zusätzliche Funktionen werden erst aufgenommen, wenn Aufwand und Nutzen zum verfügbaren Rahmen passen.

Die konkreten funktionalen und nichtfunktionalen Anforderungen, Use-Cases, Must/Should/Could-Prioritäten und Akzeptanzkriterien erarbeiten wir anschließend in „Problemstellung“.

## 4. Rollen verteilen

Rollen legen fest, wer einen Bereich im Blick behält. Sie schließen gemeinsame Arbeit oder gegenseitige Unterstützung nicht aus.

Die folgende Aufteilung ist ein Vorschlag. Die Zuordnung ist noch offen.

| Verantwortungsbereich | Aufgaben | Verantwortlich |
| --- | --- | --- |
| Koordination und Planung | Absprachen organisieren, Termine und offene Entscheidungen verfolgen | Offen |
| Anforderungen und Dokumentation | Anforderungen gemeinsam klären, Ergebnisse und Entscheidungen nachvollziehbar festhalten | Offen |
| Technische Umsetzung | Technische Fragen koordinieren, Architektur und Integration im Blick behalten | Offen |
| Qualität und Abgabe | Tests, Reviews, Bewertungskriterien und Abgabeunterlagen im Blick behalten | Offen |

Noch zu vereinbaren:

- [ ] Verantwortungsbereiche gemeinsam bestätigen und zuordnen.
- [ ] Vertretung bzw. Unterstützung bei Ausfällen klären.
- [ ] Entscheiden, ob Rollen fest bleiben oder im Projektverlauf wechseln.
- [ ] Vereinbaren, wie wir Aufgaben und Arbeitsaufwand fair verteilen.

## 5. Zielnote und Erfolgskriterien festlegen

### Bewertungsrahmen

| Punkt | Stand |
| --- | --- |
| Gemeinsame Zielnote | Offen |
| Offizielle Aufgabenstellung | Offen; Quelle hinterlegen |
| Offizielle Bewertungsmatrix | Offen; Quelle und gültige Fassung hinterlegen |
| Abgabetermin | Offen |
| Präsentationstermin und Dauer | Offen |
| Geforderte Abgabeformate und Unterlagen | Offen |
| Weitere verbindliche Vorgaben | Offen |

Das Fließdiagramm nennt als Ziel eine vollständige Erfüllung der Bewertungsmatrix. Daraus ergibt sich noch keine gemeinsam vereinbarte Zielnote. Die im Diagramm genannten Gewichtungen müssen wir mit der offiziellen Bewertungsmatrix abgleichen.

### Vorgeschlagene Erfolgskriterien für das Gesamtprojekt

- Der vereinbarte Kernumfang unterstützt die ausgewählte Alltagssituation durchgängig.
- Die priorisierten Muss-Anforderungen sind erfüllt und anhand ihrer Akzeptanzkriterien überprüft.
- Die Anwendung ist auf den vereinbarten Zielsystemen installierbar und vorführbar.
- Tests, Dokumentation und Sicherheitsaspekte werden während der Entwicklung bearbeitet.
- Entscheidungen, Aufgaben und Ergebnisse sind im Vault nachvollziehbar dokumentiert.
- Alle geforderten Unterlagen und die Präsentation sind zum vereinbarten Termin fertig.
- Wir können unsere Lösung, die wichtigsten Entscheidungen und bekannte Einschränkungen erklären.

Diese Kriterien sind ein Vorschlag. Messbare Details ergänzen wir nach Klärung der Anforderungen und Bewertungsvorgaben.

## 6. Tools festlegen

| Zweck | Tool bzw. bisheriger Stand | Noch zu klären |
| --- | --- | --- |
| Projektwissen und Verwaltung | Obsidian-Vault unter `docs` beschlossen und initialisiert | Weitere Struktur und gemeinsame Nutzung planen |
| Versionierung und Repository | Git und GitHub vorhanden | Zusammenarbeit und Branching im Entwicklungssetup konkretisieren |
| Entwicklungsumgebung | VS Code in der README genannt | Gemeinsame Empfehlung bestätigen |
| Aufgabenübersicht | Noch nicht festgelegt | Obsidian-Liste, Board oder anderes Werkzeug wählen; Doppelpflege vermeiden |
| Kommunikation und Besprechungen | Noch nicht festgelegt | Kanal und Rhythmus vereinbaren |
| Diagramme und Entwürfe | Fließdiagramm als JPEG vorhanden | Bei Bedarf ein gemeinsames Bearbeitungsformat wählen |
| Frontend-Werkzeuge | React, TypeScript, Electron und Vite eingerichtet | Technische Eignung im Lösungskonzept bestätigen |
| Weitere Technik | Rust, SQLite und externe APIs bisher in der README vorgesehen | Im Lösungskonzept bewerten und entscheiden |

**Vorschlag zur Verwaltung:** Der Vault enthält die verbindlichen Planungsstände und Entscheidungen. Wenn wir später ein zusätzliches Aufgabenwerkzeug verwenden, verlinken wir die Einträge und legen fest, wo der jeweilige Aufgabenstatus gepflegt wird.

Die Auswahl und Ausarbeitung von Architektur, Datenmodell und APIs gehört zu „Lösungskonzept“. Branching-Regeln, Coding Guidelines, CI/CD und Definition of Done folgen im „Entwicklungssetup“.

## 7. Rahmenbedingungen und erste Risiken

| Thema | Aktueller Stand | Nächster Klärungsschritt |
| --- | --- | --- |
| Zeit und Kapazität | Noch unbekannt | Abgabe, Verfügbarkeit und grobes Zeitbudget zusammentragen |
| Umfang | Mehrere Funktionsideen vorhanden, erste Version noch nicht eingegrenzt | Gemeinsamen Kernumfang und Ausschlüsse festlegen |
| Externe Daten | dhbw.app und Bahn-API als Ideen genannt | Zugang, Nutzungsbedingungen und verfügbare Daten prüfen |
| Technik | Frontend-Grundgerüst vorhanden; weitere Technik noch nicht bestätigt | Annahmen im Lösungskonzept prüfen |
| Bewertung | Diagramm vorhanden; offizielle Vorgaben noch nicht hinterlegt | Aufgabenstellung und Bewertungsmatrix beschaffen und abgleichen |
| Zusammenarbeit | Gemeinsamer Vault eingerichtet; Abstimmungsregeln noch offen | Rollen, Kommunikationskanal und Rhythmus vereinbaren |

Budget, mögliche Kosten und weitere verbindliche Rahmenbedingungen sind noch offen. Die detaillierte Aufwandsschätzung, Meilensteine und Kostenplanung folgen im Lösungskonzept.

## 8. Entscheidungen festhalten

| Entscheidung | Status | Begründung bzw. offene Ergänzung |
| --- | --- | --- |
| `docs` direkt als Obsidian-Vault verwenden | Beschlossen | Gemeinsame Basis für Projektwissen und Verwaltung |
| Planung am vorhandenen Fließdiagramm ausrichten | Beschlossen | Vorgegebenes Vorgehen für die nächsten Schritte |
| Mit „Projektstart“ beginnen und Informationen in einer Markdown-Datei sammeln | Beschlossen | Zuerst den gemeinsamen Projektrahmen klären |
| Weitere Ordnerstruktur des Vaults | Offen | Auf Grundlage des Ablaufs gemeinsam planen |
| Teamabsprachen, Scope, Rollen, Zielnote und weitere Tools | Offen | Vorschläge dieser Notiz gemeinsam durchgehen |

Neue Beschlüsse ergänzen wir mit Datum, beteiligten Personen und einer kurzen Begründung. Die Vorschläge dieser Notiz gelten erst nach gemeinsamer Abstimmung als beschlossen.

## 9. Wann ist „Projektstart“ abgeschlossen?

- [ ] Teamzusammensetzung, Erwartungen und verfügbare Zeit sind abgestimmt.
- [ ] Kommunikationskanal und Abstimmungsrhythmus sind vereinbart.
- [ ] Projektziel, grober Umfang und bewusste Ausschlüsse sind festgehalten.
- [ ] Verantwortungsbereiche sind zugeordnet.
- [ ] Zielnote und gemeinsame Erfolgskriterien sind vereinbart.
- [ ] Aufgabenstellung, Bewertungsmatrix und verbindliche Termine sind hinterlegt.
- [ ] Die grundlegenden Werkzeuge und deren Verwendung sind abgestimmt.
- [ ] Verbleibende offene Punkte haben eine verantwortliche Person und einen Klärungstermin; sie verhindern den nächsten Schritt nicht.
- [ ] Das Team hat den Projektstart gemeinsam als abgeschlossen bestätigt.

**Nächster Schritt laut Fließdiagramm:** „Problemstellung“ – Zielgruppe und Stakeholder analysieren, Anforderungen und Use-Cases erarbeiten, priorisieren und Akzeptanzkriterien festlegen. Diese Notiz bleibt der Ausgangspunkt und wird bei Änderungen am Projektrahmen aktualisiert.
