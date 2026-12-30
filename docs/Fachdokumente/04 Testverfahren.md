# Testverfahren

## 1. Ziel

Die Tests prüfen, ob das Student Dashboard die Anforderungen aus [[02 Anforderungen]] erfüllt. Neben den normalen Anwendungsfällen werden fehlerhafte Eingaben, Ausfälle externer Dienste und die dauerhafte Speicherung persönlicher Daten geprüft.

## 2. Testarten

| Testart | Anwendung im Projekt |
| --- | --- |
| Unit-Test | Einzelne Funktionen prüfen, z. B. Datumsberechnungen, Kursnormalisierung und Eingabevalidierung. |
| Integrationstest | Zusammenspiel von Rust-API und SQLite prüfen. Für Datenbanktests werden isolierte Testdatenbanken mit den regulären Migrationen verwendet. |
| Komponententest | React-Komponenten und ihre Lade-, Leer- und Fehlerzustände prüfen. |
| Systemtest (E2E) | Vollständige Abläufe über Electron, Frontend, Backend und Datenbank prüfen. |
| Abnahmetest | Kernfunktionen anhand der fachlichen Anforderungen manuell prüfen, einschließlich Bedienbarkeit und Installation. |

Negativ- und Grenzwerttests werden dort ergänzt, wo fehlerhafte Eingaben oder Extremwerte auftreten können. Externe Dienste wie Rapla werden bei automatisierten Tests möglichst durch kontrollierte Antworten ersetzt. Die reale Anbindung wird zusätzlich separat geprüft.

## 3. Testfälle

| ID | Bezug | Durchführung | Erwartetes Ergebnis |
| --- | --- | --- | --- |
| T01 | Profil | Zwischen zwei Profilen mit unterschiedlichen Einträgen wechseln. | Es erscheinen nur die zum ausgewählten Profil gehörenden persönlichen Einträge. |
| T02 | F1 | Stundenplan für einen Tag mit Veranstaltungen abrufen. | Fach, Uhrzeit, Raum und Dozent werden angezeigt, soweit verfügbar. |
| T03 | F1 | Vorlesungsfreien Tag abrufen. | Ein entsprechender Hinweis erscheint. |
| T04 | F1 | Tageswechsel bzw. Beginn und Ende einer Veranstaltung simulieren. | Tagesplan und Vorlesungsstatus werden korrekt aktualisiert. |
| T05 | F2 | Gültigen Link anlegen, bearbeiten, öffnen und löschen. | Änderungen werden gespeichert; der Link öffnet sich im Browser. |
| T06 | F2 | Ungültige URL oder unzulässiges URL-Schema eingeben. | Eingabe wird abgelehnt. |
| T07 | F3 | Markdown-Notiz speichern und Anwendung neu starten. | Inhalt bleibt unverändert erhalten. |
| T08 | F3 | Notiz am Größenlimit und oberhalb des Limits speichern; Speicherfehler simulieren. | Zulässige Inhalte werden gespeichert; unzulässige Eingaben werden abgewiesen, der Editorinhalt bleibt bei Fehlern erhalten. |
| T09 | F4 | Aufgabe anlegen, bearbeiten, erledigen und löschen; nach Änderungen neu starten. | Änderungen bleiben erhalten; gelöschte Aufgaben werden nicht mehr angezeigt. |
| T10 | F4 | Aufgabe ohne Titel, ohne Fach und mit vergangener Fälligkeit prüfen. | Leerer Titel wird abgelehnt; Fach ist optional; vergangene Fälligkeit wird als überfällig angezeigt. |
| T11 | F5 | Heimfahrt ab einer definierten Abfahrtszeit mit kontrollierten Anbieterdaten abrufen. | Keine angezeigte Verbindung fährt vor der gewählten Zeit ab. |
| T12 | F1, F5 | Ausfall und leere Antwort des externen Dienstes simulieren. | Fehler und leere Ergebnisse sind unterscheidbar; lokale Einträge bleiben nutzbar. |
| T13 | Sicherheit | SQL-Sonderzeichen in persönlichen Eingaben und eine Notiz mit ausführbarem HTML prüfen. | Eingaben werden als Daten verarbeitet; kein HTML oder Skript wird unkontrolliert ausgeführt. |
| T14 | Bedienbarkeit | Kernfunktionen per Tastatur, in beiden Farbmodi und bei 200 % Vergrößerung prüfen. | Funktionen bleiben erreichbar und Inhalte lesbar. |
| T15 | Performance | Ansicht mit lokalen Testdaten öffnen und Ladezeit messen. | Lokale Inhalte erscheinen innerhalb von zwei Sekunden. |
| T16 | Auslieferung | Installationspaket auf dem vereinbarten Zielsystem installieren, starten und nach Dateneingabe neu starten. | Frontend und Backend starten; gespeicherte Daten bleiben erhalten. |

F6 (Wetter) wird nur geprüft, wenn die optionale Funktion umgesetzt wird. Die Tabelle ist ein geplanter Testfallkatalog und kein Nachweis bereits bestandener Tests.

## 4. Automatisierte Prüfung

GitHub Actions führt bei Pull Requests nach `main` und Änderungen auf `main` die vorhandenen Qualitätsprüfungen aus:

- **Rust:** Formatprüfung, Clippy, Tests und Build.
- **Frontend:** Lint, Typecheck und Build.
- **HTTP-Smoke-Test:** Start des Backends mit einer temporären Datenbank und Prüfung von `GET /`.

Das CI-Gate verhindert einen Merge bei fehlgeschlagenen Pflichtprüfungen. Neu eingeführte Frontend- und Systemtests sollen in die CI aufgenommen werden.

## 5. Testprotokoll und Abnahme

Für jeden ausgeführten Test werden Datum, getesteter Commit, Test-ID, Ist-Ergebnis und Status festgehalten. Bei Bedarf werden Testumgebung, Testdaten oder CI-Link ergänzt.

| Datum | Commit | Test-ID | Ist-Ergebnis / Nachweis | Status |
| --- | --- | --- | --- | --- |
| | | | | |

Status: bestanden, fehlgeschlagen, blockiert oder nicht ausgeführt.

Fehlgeschlagene Tests werden nach der Fehlerbehebung erneut ausgeführt. Vor der Abgabe prüfen beide Teammitglieder die Must-Anforderungen F1–F5. Kritische Fehler, insbesondere Datenverlust und Sicherheitsprobleme, müssen vorher behoben sein.

## 6. Bisherige Nachweise

Die bisherige Projektdokumentation nennt folgende historische Prüfergebnisse:

- **28.10.2026:** 26 erfolgreiche Backendtests und ein bestandener HTTP-Smoke-Test auf `main` (`b11b312`); [CI-Lauf](https://github.com/WH0999/Student-Dashboard/actions/runs/40757029891).
- **30.10.2026:** 23 erfolgreiche Frontendtests und sechs Electron-Testszenarien mit kontrollierten HTTP-Antworten; siehe [[FE-007 Tagesstundenplan fuer ausgewaehltes Profil anzeigen]].

Diese Ergebnisse beziehen sich auf die damaligen Entwicklungsstände. Die Testfälle aus Abschnitt 3 erhalten ihren Status erst anhand eines konkreten Prüfnachweises.
