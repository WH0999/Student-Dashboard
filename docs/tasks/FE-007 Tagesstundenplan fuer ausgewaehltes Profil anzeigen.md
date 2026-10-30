---
projekt: Student Dashboard
typ: Aufgabe
phase: "[[05 Iterativer Entwicklungszyklus]]"
status: In Arbeit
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
  - api
  - stundenplan
---

# FE-007 Tagesstundenplan fuer ausgewaehltes Profil anzeigen

## Beschreibung

Den dokumentierten Tagesstundenplan über die vorhandene Main-/Preload-Brücke laden und für das ausgewählte Profil in TimetableCard anzeigen. Grundlage: [[Student Dashboard HTTP API]] und die nach frontend übernommene [[FE-002 Profile ueber Electron mit Backend verbinden]].

## Fertig, wenn

- [x] Gemeinsames Modell `Lecture` entspricht der dokumentierten Antwort einschließlich nullable Metadaten und Raumliste.
- [x] `getDaySchedule(profileId, date)` ist typisiert über Main/Preload verfügbar; Eingaben und Antworten werden geprüft.
- [x] Ausgewähltes Profil und lokales Kalenderdatum bestimmen die Tagesabfrage.
- [x] Uhrzeit, Fach, Räume und vorhandener Dozent werden angezeigt; fehlende optionale Angaben verständlich behandelt.
- [ ] Ladezustand, fehlende Profilauswahl, freier Tag und Fehler sind unterscheidbar; alte Antworten überschreiben nach Profil-/Datumswechsel keine neuen Daten.
- [ ] Passende Prüfungen einschließlich echtem Backend-Durchlauf dokumentiert.
- [ ] PR, Review und Übernahme nach `main` dokumentiert.

## Kleine Umsetzungsschritte

1. Nur `Lecture` in der gemeinsamen Typdatei ergänzen.
2. HTTP-Abfrage und Validierung im Main-Prozess ergänzen.
3. IPC-Methode, Preload und gemeinsame API-Typen erweitern.
4. Profil-ID an TimetableCard übergeben und Laden implementieren.
5. Darstellung und Zustände ergänzen und prüfen.

## Aktueller Stand

30.10.2026: PR #13 ist nach frontend gemergt, der Worktree ist aktualisiert. Der Nutzer hat `Lecture` in `frontend/src/shared/api.ts` sowie `isLecture` und `isValidScheduleDate` in `frontend/src/main/backend/schedule.ts` ergänzt. Die Felder stimmen mit dem dokumentierten API-Modell überein. `isLecture` prüft bislang die Form der Daten und Feldtypen; die Zeitstrings werden noch nicht auf gültige Zeitstempel geprüft. `isValidScheduleDate` prüft Datumsformat und Kalendergültigkeit. Der Main-/Preload-Typecheck des vorhandenen Codes ist erfolgreich.

Der Nutzer hat `getDaySchedule` mit Eingabeprüfung, festem lokalen Endpunkt, Timeout und Prüfung der HTTP-/JSON-Antwort im Main-Client ergänzt und `ApiResult` um `invalid-request` erweitert. Beide Typechecks sind erfolgreich. Eine einmalige Node-Prüfung des tatsächlichen Clients mit kontrollierten Fetch-Antworten hat elf Fälle erfolgreich geprüft: gültige Daten einschließlich Ziel-URL und Requestoptionen, leerer Tag, ungültiges Kalenderdatum, falsches Datumsformat, nichtpositive ID, unsichere Integer-ID, HTTP 502 mit leerem Body, fehlerhaftes JSON, ungültige Vorlesungsstruktur, Verbindungsfehler und Timeout. Diese Checks sind noch nicht als Testdatei versioniert und verwenden weder das echte Backend noch Rapla.

Der Nutzer hat `schedule-ipc.ts` mit `registerScheduleHandlers` ergänzt und den Handler in Main registriert. Das fehlende Trennkomma in `API_CHANNELS` und der versehentliche Main-Import in der gemeinsamen Typdatei sind korrigiert. `DashboardApi` und das Preload-Objekt enthalten jetzt `getDaySchedule(profileId, date)`. Der Nutzer hat die erfolgreiche Ausgabe beider Typechecks übermittelt; die geänderten Dateien wurden zusätzlich gelesen.

Der Nutzer hatte zunächst eine leere Profilliste gemeldet. Die erforderlichen Profilangaben wurden anschließend einzeln erfragt und ein fertiger PowerShell-Aufruf für `POST /profiles` bereitgestellt. Der Nutzer hat die Ausführung bestätigt und einen Screenshot des im Dashboard sichtbaren Profils übermittelt. Die Profilauswahl mit echten Daten ist damit auch manuell bestätigt. Persönliche Profilwerte werden nicht zusätzlich in dieser Aufgabennotiz gespeichert.

Der Nutzer hat anschließend `window.api.getDaySchedule` für den 30.10.2026 über die Electron-Konsole ausgeführt und einen Screenshot mit einer tatsächlich zurückgegebenen Veranstaltung übermittelt. Der vollständige Leseweg Renderer → Preload → IPC → Main → Rust-API → externe Stundenplanquelle ist damit für den Erfolgsfall manuell bestätigt. Ein leerer Dozentenstring und UTC-Zeitstempel mit `Z` kommen in der tatsächlichen Antwort vor; bei der Darstellung sollen fehlende Angaben und lokale Uhrzeiten berücksichtigt werden. Es wurden nicht sämtliche Fehlerfälle mit dem echten Backend geprüft.

Der Nutzer hat die ausgewählte Profil-ID als Prop an `TimetableCard` übergeben. Bei fehlender Auswahl zeigt die Karte einen Hinweis. Diese Änderungen wurden gelesen; der Renderer-Typecheck ist erfolgreich.

Der Nutzer hat das Laden in TimetableCard umgesetzt und die erfolgreiche Anzeige im Dashboard bestätigt. Der aktuelle Code wurde gelesen; der Renderer-Typecheck ist erfolgreich. Beim Profilwechsel wird über einen profilabhängigen React-Key der Karten-State zurückgesetzt. Das Effect-Cleanup ignoriert verspätete Antworten. Lade-, Leer- und Fehlerzustände sowie zunächst die Veranstaltungsnamen sind implementiert. Die Benutzerbestätigung belegt den Erfolgsfall; sämtliche UI-Fehlerfälle und schnelle Profilwechsel wurden noch nicht manuell oder automatisiert abgenommen.

Der Nutzer hat Start-/Endzeit, Räume und gegebenenfalls Dozent pro Veranstaltung ergänzt. Der Code wurde gelesen, der Renderer-Typecheck ist erfolgreich. Uhrzeiten werden mit `Intl.DateTimeFormat` in `Europe/Berlin` dargestellt; die Sommer-/Winterzeitumrechnung des Formatters wurde für die zurückgegebenen UTC-Zeitpunkte des 30.10.2026 separat geprüft. Leere Raumstrings werden nach Trimmen entfernt; fehlende Raumangaben erhalten einen Hinweis, leere/null Dozentenangaben werden nicht angezeigt. Die explizite manuelle Abnahme aller Detail- und Fallbackanzeigen steht noch aus.

Der Nutzer hat `TimetableCard.css` angelegt, den Import ergänzt und das funktionierende Styling bestätigt. CSS und Import wurden gelesen. Die Einträge besitzen eine Zeitspalte und Vorlesungsdetails, passende Abstände und Rahmen sowie einen Umbruch bei schmalem Viewport. Ein gesonderter Vergrößerungs-, Kontrast- oder Screenreader-Test wurde nicht durchgeführt.

Der Nutzer hat die Hervorhebung anhand von `Startzeit <= jetzt < Endzeit` implementiert. Der Code wurde gelesen und beide Typechecks sind erfolgreich. Ein separater Uhrzeit-State und ein beim Entfernen der Karte aufgeräumtes Ein-Sekunden-Intervall aktualisieren die Markierung; der vorhandene Abruf-Effect bleibt nur von der Profil-ID abhängig. Ein CSS-Modifier und der sichtbare Text `Jetzt` vermitteln den Zustand. Eine ausdrückliche manuelle Abnahme des Wechsels an einer Veranstaltungsgrenze steht noch aus. Sechs separat ausgeführte Prüfungen der Vergleichslogik bestätigen Start inklusive, Ende exklusive sowie äquivalente Zeitzonenangaben. Bei zeitlich überlappenden Vorlesungen erfüllt jede laufende Veranstaltung die Markierungsbedingung; eine Auswahlregel für die spätere einzelne Statusanzeige ist damit nicht festgelegt.

Nächster kleiner Schritt ist eine Aktualisieren-Schaltfläche für die Tagesabfrage. Sie soll einen erneuten Abruf nach einem Fehler ermöglichen, ohne das Profil wechseln zu müssen. Diese Schaltfläche ist noch nicht implementiert.

Ein automatisch aktualisierter Kalendertag bei über Mitternacht geöffneter Anwendung ist bislang nicht umgesetzt.

Vorlesungslinks und die automatische Statusberechnung sind zusätzliche Schritte. Die Statusanzeige muss später unabhängig vom in der Kachel ausgewählten Datum den aktuellen Stundenplan verwenden.

## Prüfung vor dem Zwischencommit

30.10.2026: Auf Nutzerwunsch den Stand zum Committen vorbereitet. Die acht geänderten Frontenddateien wurden gezielt mit der vorhandenen Prettier-Konfiguration formatiert; keine fachlichen Änderungen durch diese Formatierung.

- `npm run lint`: erfolgreich, keine Fehler oder Warnungen.
- `npm run build`: erfolgreich, einschließlich beider Typechecks.
- `npm test`: alle 14 vorhandenen Profil-HTTP-Clienttests erfolgreich. Diese Tests sind keine automatisierte Abdeckung der neuen Tagesplanfunktion.
- `git diff --check`: erfolgreich.
- Tagesplanfunktion: frühere elf kontrollierte Clientprüfungen und erfolgreicher manueller Echtbackend-/UI-Test sind oben dokumentiert. Es wurde in diesem Vorbereitungsschritt kein weiterer Electron-Integrationstest gestartet.
- Empfohlene Aufteilung: Main-/Preload-API, Stundenplan-Karte mit CSS und separater Doku-Commit. Der Nutzer erstellt die Commits selbst.

Aktualisieren-Schaltfläche, automatischer Tageswechsel und vollständige Fehlerfall-/Barrierefreiheitsabnahme bleiben offen. Dieser Zwischencommit ist keine Fertigmeldung der gesamten Aufgabe.
