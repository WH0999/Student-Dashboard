# Student Dashboard

**Software Engineering · DHBW Mannheim · Kristian Kleinschmidt und Julian Mennenöh**

Das Student Dashboard zeigt Studierenden den heutigen Rapla-Stundenplan für ihren Kurs. In der Desktop-App lässt sich ein gespeichertes Profil auswählen, der Tagesplan aktualisieren und die laufende Vorlesung erkennen. Der Plan wechselt um Mitternacht automatisch zum nächsten Tag.

> **Entwicklungsstand vom 30.12.2026** · Für eine lokale Demonstration den Branch [`frontend`](https://github.com/WH0999/Student-Dashboard/tree/frontend) verwenden. Er enthält auch das Rust-Backend. Die Profilauswahl und die Tagesplankarte sind noch nicht in `main` integriert.

## Einstieg für die Projektbewertung

| Bereich | Was ist dort zu finden? |
| --- | --- |
| [Fachdokumente](https://github.com/WH0999/Student-Dashboard/tree/organisation/resources/docs/Fachdokumente) | Vision, Anforderungen NF1–NF5 und F1–F6, Use Cases und Testverfahren |
| [Lösungskonzept](https://github.com/WH0999/Student-Dashboard/blob/organisation/resources/docs/03%20L%C3%B6sungskonzept.md) | Architektur, Datenmodell, Meilensteine und geplante Auslieferung |
| [Tagesplan](https://github.com/WH0999/Student-Dashboard/blob/organisation/resources/docs/resources/Sequenzdiagramm%20Tagesstundenplan.md) | Anfrageweg von der Profilauswahl bis zur Rapla-Antwort |
| [Backend auf main](https://github.com/WH0999/Student-Dashboard/tree/main/backend) | Rust-API, SQLite-Migrationen und Tests |
| [Frontend](https://github.com/WH0999/Student-Dashboard/tree/frontend/frontend) | Electron, React und TypeScript mit [Profilauswahl](https://github.com/WH0999/Student-Dashboard/pull/13) und [Tagesplan](https://github.com/WH0999/Student-Dashboard/pull/14) |

Die Projektdokumentation liegt im Branch [`organisation/resources`](https://github.com/WH0999/Student-Dashboard/tree/organisation/resources/docs). Für die verlinkte Ansicht in Obsidian den Ordner `docs` dieses Branches als Vault öffnen.

Die Einstellungen unter `docs/.obsidian/` bleiben lokal. Im Vault die Kernplugins **Vorlagen** und **Bases** aktivieren und `templates` als Vorlagenordner einstellen. Das Board liegt unter `Organisation/Todos.base`.

## Funktionsumfang

| Funktion | Stand |
| --- | --- |
| Lokale Profile | Die API kann Profile anlegen und ändern. In der App lassen sich vorhandene Profile auswählen. |
| Stundenplan | Der heutige Plan zeigt Fach, Uhrzeit, Räume und Lehrpersonen, soweit geliefert. Die separate Statusleiste zeigt noch Beispieldaten. Freie Tageswahl und Live-Restzeit sind geplant. |
| Fachlinks und Notizen | Die API speichert Links und eine Markdown-Notiz je Profil und Fach. Die Bedienoberflächen fehlen noch. |
| Aufgaben und Termine | Fälligkeiten, optionale Fachzuordnung und Erledigungsstatus sind geplant. |
| Heimfahrt | Das Profil speichert die Heimathaltestellen-ID. Die Auswahl und Anbindung eines Fahrplandienstes stehen aus. |

## Lokal starten

Die Anleitung gilt für einen neuen Klon unter Windows mit PowerShell. Benötigt werden Git, Node.js 24.14.1 mit npm und Rust über rustup. Die Datei `backend/rust-toolchain.toml` legt Rust 1.99.1 fest. Port 8081 muss frei sein. Für aktuelle Veranstaltungen ist eine Internetverbindung erforderlich.

### 1. Backend starten

```powershell
git clone --branch frontend https://github.com/WH0999/Student-Dashboard.git
Set-Location Student-Dashboard/backend
cargo run --locked
```

Das Terminal geöffnet lassen. Beim Start legt die API die SQLite-Datei `dashboard.db` im Arbeitsverzeichnis an und führt die Migrationen aus. Für diesen Start sind weder eine eigene Datenbankinstallation noch eine `.env`-Datei erforderlich.

### 2. Profil prüfen oder einmalig anlegen

Ein zweites Terminal im geklonten Ordner `Student-Dashboard` öffnen. Sobald die API läuft, zeigt dieser Befehl die vorhandenen Profile.

```powershell
Invoke-RestMethod -Uri 'http://127.0.0.1:8081/profiles'
```

Bei einer neuen Datenbank ist die Liste leer. Das folgende Beispiel legt ein lokales Testprofil an. Für reale Veranstaltungen bei `course` die gültige Kurskennung des gewählten Standorts einsetzen.

```powershell
$profil = @{
    name = 'Demo'
    dhbw = 'Mannheim'
    course = 'TINF26'
    home_station_id = '8000244'
} | ConvertTo-Json

Invoke-RestMethod -Method Post -Uri 'http://127.0.0.1:8081/profiles' -ContentType 'application/json' -Body $profil
```

### 3. Desktop-App öffnen

Im zweiten Terminal aus dem Projektstamm ausführen.

```powershell
npm --prefix frontend ci
npm --prefix frontend run dev
```

Im Electron-Fenster das Profil auswählen. Die Tagesplankarte unterscheidet einen vorlesungsfreien Tag von einem fehlgeschlagenen Abruf. Bei Verbindungsproblemen zuerst prüfen, ob die [lokale API](http://127.0.0.1:8081/) erreichbar ist.

## Tests und Build

Auf `frontend` nach der Installation aus dem Projektstamm ausführen. Für den Electron-Test des Tageswechsels zuerst das Frontend bauen.

```powershell
Push-Location backend
cargo test --locked
Pop-Location
npm --prefix frontend run lint
npm --prefix frontend test
npm --prefix frontend run build
npm --prefix frontend run test:timetable
```

Der Tageswechseltest verwendet eine kontrollierte Uhr und simulierte HTTP-Antworten. Die [Testdokumentation](https://github.com/WH0999/Student-Dashboard/blob/organisation/resources/docs/Fachdokumente/Testverfahren.md) trennt bisherige Ergebnisse von geplanten Abnahmetests. Die [CI-Konfiguration](https://github.com/WH0999/Student-Dashboard/blob/main/.github/workflows/ci.yml) beschreibt die automatischen Prüfungen auf `main`.

## Lokale Daten

Profile und persönliche Einträge liegen in SQLite. Das Backend ermittelt aus Standort und Kurs die Kennung für die externe Rapla-Abfrage über dhbw.app. Datenbankdateien und lokale Zugangsdaten gehören nicht ins Repository. Details stehen in der [HTTP-API-Dokumentation](https://github.com/WH0999/Student-Dashboard/blob/organisation/resources/docs/resources/Student%20Dashboard%20HTTP%20API.md).
