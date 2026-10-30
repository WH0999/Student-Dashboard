---
projekt: Student Dashboard
typ: Aufgabe
phase: "[[05 Iterativer Entwicklungszyklus]]"
status: Review
verantwortlich:
  - Kristian
prioritaet: Mittel
faellig:
erstellt: 2026-10-30
bereich: Frontend
branch: frontend-day-schedule
pull_request: https://github.com/WH0999/Student-Dashboard/pull/14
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
- [x] Ladezustand, fehlende Profilauswahl, freier Tag und Fehler sind unterscheidbar; alte Antworten überschreiben nach Profil-/Datumswechsel keine neuen Daten.
- [x] Passende Prüfungen einschließlich echtem Backend-Durchlauf dokumentiert.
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

Der Nutzer hat die Aktualisieren-Schaltfläche ergänzt und ihre Funktion bestätigt. Der Code wurde gelesen und beide Typechecks sind erfolgreich. Ein zusätzlicher Versuchszähler startet den vorhandenen Abruf-Effect erneut; der Klick setzt die Karte auf den Ladezustand. Bei fehlendem Profil oder laufendem Abruf ist die Schaltfläche deaktiviert. Überschrift und Button besitzen einen gemeinsamen Kopfbereich. Die Uhrzeitaktualisierung bleibt unabhängig vom Versuchszähler.

Der Nutzer hat den manuellen Fehler-/Wiederherstellungsfall als bestanden bestätigt: eigenes Backend beenden, Aktualisieren klicken und Fehlermeldung erhalten; Backend im selben Arbeitsordner neu starten und über denselben Button wieder erfolgreich laden. Ein Profilwechsel war dafür nicht erforderlich. Diese Abnahme ist eine Benutzerbestätigung des beschriebenen manuellen Tests, kein neu ausgeführter automatisierter Test.

Auf direkte Anweisung des Nutzers hat Codex den automatischen Tageswechsel implementiert. Die Hilfsfunktion `getScheduleDate` leitet das Abfragedatum aus dem laufenden Uhrzeit-State in `Europe/Berlin` ab. Nur ein verändertes Datum oder ein neuer Abrufversuch löst eine weitere Tagesabfrage aus; die Sekundenticks allein verursachen keine zusätzlichen API-Aufrufe. Fokus- und Sichtbarkeitswechsel aktualisieren die Uhr sofort und werden beim Entfernen der Karte aufgeräumt.

Antworten tragen einen Schlüssel aus Profil-ID, Abfragedatum und Versuchszähler. Solange der gespeicherte Antwortschlüssel nicht zur aktuellen Anfrage passt, zeigt die Karte den Ladezustand und deaktiviert den Aktualisieren-Button. Dadurch werden Vortagsdaten unmittelbar ausgeblendet. Das vorhandene Effect-Cleanup ignoriert verspätete Antworten. Auch Fehlermeldungen gehören zur jeweiligen Anfrage und werden nicht auf einen anderen Tag übertragen.

Vorlesungslinks und die automatische Statusberechnung sind zusätzliche Schritte. Die Statusanzeige muss später unabhängig vom in der Kachel ausgewählten Datum den aktuellen Stundenplan verwenden.

## Prüfung vor dem Zwischencommit

30.10.2026: Auf Nutzerwunsch den Stand zum Committen vorbereitet. Die acht geänderten Frontenddateien wurden gezielt mit der vorhandenen Prettier-Konfiguration formatiert; keine fachlichen Änderungen durch diese Formatierung.

- `npm run lint`: erfolgreich, keine Fehler oder Warnungen.
- `npm run build`: erfolgreich, einschließlich beider Typechecks.
- `npm test`: alle 14 vorhandenen Profil-HTTP-Clienttests erfolgreich. Diese Tests sind keine automatisierte Abdeckung der neuen Tagesplanfunktion.
- `git diff --check`: erfolgreich.
- Tagesplanfunktion: frühere elf kontrollierte Clientprüfungen und erfolgreicher manueller Echtbackend-/UI-Test sind oben dokumentiert. Es wurde in diesem Vorbereitungsschritt kein weiterer Electron-Integrationstest gestartet.
- Empfohlene Aufteilung: Main-/Preload-API, Stundenplan-Karte mit CSS und separater Doku-Commit. Der Nutzer erstellt die Commits selbst.

Zum Zeitpunkt des Zwischencommits waren Aktualisieren-Schaltfläche und automatischer Tageswechsel noch offen; beide wurden danach umgesetzt. Die vollständige Fehlerfall-/Barrierefreiheitsabnahme bleibt offen. Dieser Zwischencommit ist keine Fertigmeldung der gesamten Aufgabe.

## Gesicherter Zwischenstand

30.10.2026: Nutzer hat den Feature-Branch `frontend-day-schedule` angelegt und die Änderungen selbst committed. Der saubere Codeworktree steht auf diesem Branch und ist laut lokalem Remote-Tracking mit `origin/frontend-day-schedule` synchron.

- `ca7ead3`: typisierte Tagesplan-API-Brücke.
- `6707372`: Tagesplan-Karte einschließlich aktueller Vorlesungsmarkierung.
- `15a9e3f`: manuelle Aktualisierung und automatischer Tageswechsel.
- `3a893b2`: automatisierte Tests und Dokumentation des Tageswechsels.
- `7bb46db` auf `organisation/resources`: Boardfortschritt und Prüfergebnisse.
- `b224cc9` auf `organisation/resources`: Fortschritt der Aktualisierungsfunktion und Tageswechsel-Prüfergebnisse.

Der ursprünglich vorgeschlagene Name mit `codex/` wird für diese Aufgabe nicht verwendet. Alle vier Code-Commits sind veröffentlicht; der Nutzer hat [PR #14](https://github.com/WH0999/Student-Dashboard/pull/14) gegen `frontend` erstellt und anschließend selbst mit Merge-Commit `b461f6a` übernommen.

## Prüfung des automatischen Tageswechsels

30.10.2026, lokal auf `frontend-day-schedule`:

- `npm run build`: erfolgreich, einschließlich beider Typechecks.
- `npm run lint`: erfolgreich, ohne Fehler oder Warnungen.
- `npm test`: 23 erfolgreiche Tests, davon 14 bestehende Profil-Clienttests und neun neue Tests der Kalenderdatumsfunktion. Abgedeckt sind Berliner Mitternacht in Sommer/Winter, Jahreswechsel, Schalttag, Herbst-Zeitumstellung und ein abweichender Eingabeoffset.
- `npm run test:timetable`: erfolgreich in einer eigenen unsichtbaren Electron-Instanz mit kontrollierter Renderer-Uhr und simulierten HTTP-Antworten im Main-Prozess. Der tatsächliche Renderer-/Preload-/IPC-/HTTP-Clientpfad wird verwendet; weder das laufende Rust-Backend noch gespeicherte Nutzerprofile werden aufgerufen oder verändert.
- Die sechs Electron-Szenarien prüfen: keine Tagesabfrage ohne Profil; korrektes Berliner Datum vor Mitternacht; keine wiederholten Abrufe bei Sekundenticks am selben Tag; genau einen neuen Abruf bei Mitternacht mit sofort ausgeblendeten Vortagsdaten; Datumskorrektur bei Fokus und Ignorieren einer verspäteten Vortagsantwort nach einem neuen Fehler; erfolgreicher erneuter Abruf eines leeren Tages.
- Der Testlauf erfordert kein Warten auf echte Mitternacht und verstellt nicht die Systemuhr. Neue Testbefehle und Verhalten sind im Frontend-README dokumentiert. Die CI ruft den neuen Electron-Test noch nicht automatisch auf.

Noch nicht durchgeführt: dedizierte Vergrößerungs-/Kontrast-/Screenreader-Abnahme und vollständige fachliche Review-/Main-Integration. Die Statusleiste verwendet weiterhin ihre bisherigen Beispieldaten.

## PR und Review

30.10.2026: Vor dem Merge bestätigte GitHub den vorgesehenen PR-Umfang von vier Commits und 14 geänderten Dateien. Base war `frontend` bei `dc95b06`, Head `frontend-day-schedule` bei `3a893b2`. Der PR ist mit dem Codex-Chat verknüpft.

Der Nutzer hat den Merge selbst durchgeführt; GitHub bestätigt PR #14 als geschlossen und gemergt nach `frontend` mit Merge-Commit `b461f6ab36fb30b36a4f8f1eea7179ae9b55398a`. Eine gesonderte Reviewerzustimmung oder Integration nach `main` wird damit nicht behauptet. Bis zur dokumentierten Gesamtabnahme bleibt die Aufgabe auf `Review`.

Der lokale Frontend-Worktree steht bei der Prüfung noch auf `frontend-day-schedule`; der lokale Branch `frontend` ist noch bei `dc95b06`. Vor dem nächsten Entwicklungsschritt auf `frontend` wechseln und diesen mit `git pull --ff-only origin frontend` aktualisieren. Anschließend die gemeinsame Datenbasis für Stundenplan-Karte und Statusanzeige in kleinen Schritten vorbereiten.
