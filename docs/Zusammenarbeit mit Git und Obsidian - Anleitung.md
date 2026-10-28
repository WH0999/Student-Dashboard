---
projekt: Student Dashboard
typ: Anleitung
phase: Entwicklungssetup
status: Bereit
verantwortlich:
  - Kristian
erstellt: 2026-10-24
tags:
  - projektverwaltung
  - git
  - zusammenarbeit
---

# Zusammenarbeit mit Git und Obsidian – Anleitung

Die Arbeitsregeln stehen in [[Zusammenarbeit mit Git und Obsidian - Konzept]]. Diese Anleitung setzt sie unter Windows mit PowerShell um. Befehle werden einzeln bzw. blockweise ausgeführt; bei einem Fehler wird der Ablauf angehalten und die Ursache geklärt.

**Lesereihenfolge:** Abschnitte 1–5 einmalig einrichten; Abschnitte 6–7 für die tägliche Arbeit verwenden; Abschnitt 9 bei Problemen aufschlagen. Abschnitt 10 dient zur gemeinsamen Abnahme der Einrichtung.

**Aktualisierung am 25.10.2026:** `backend/main` ist der bestätigte dauerhafte Backendbranch; `frontend` existiert bereits. Bei Kristian sind Organisations- und Frontendworktree vorhanden, Vorlage und Board wurden erweitert. Julians bestehende Branches `backend/http` und `backend/profiles` vor der Integration gezielt prüfen. Nur noch fehlende Einrichtungsschritte ausführen. GitHub-Schutz und CI werden nach [[GitHub - Branch Rules und CI-CD Walkthrough]] eingeführt; das Zielkonzept steht in [[CI-CD - Konzept]]. Die Dokumentation aktiviert diese Einstellungen nicht.

## 1. Voraussetzungen und Ausgangsordner

Benötigt werden Git, Obsidian, VS Code und Schreibzugriff auf `WH0999/Student-Dashboard`. Für die späteren Codeprüfungen zusätzlich Rust/Cargo sowie eine zu `frontend/package.json` passende Node.js-/npm-Installation.

Für diese Anleitung ist `Student-Dashboard` der Organisationsordner auf `organisation/resources`. Bei Kristian ist das der bereits vorhandene Projektordner. Eine andere Person ohne diesen Clone öffnet PowerShell im gewünschten übergeordneten Arbeitsordner und führt aus:

```powershell
git clone --branch organisation/resources https://github.com/WH0999/Student-Dashboard.git Student-Dashboard
Set-Location ./Student-Dashboard
```

Wer diesen Clone schon besitzt, öffnet stattdessen ein Terminal direkt in seinem Repository-Hauptordner und klont nicht erneut. Neue Clones nach Möglichkeit außerhalb von OneDrive oder ähnlichen Dateisync-Ordnern anlegen. Den vorhandenen Projektordner für diese Anleitung nicht verschieben.

Zu Beginn im Repository-Hauptordner prüfen:

```powershell
git status --short --branch
git branch --show-current
git worktree list
git remote -v
```

Erwartet werden `organisation/resources` und als `origin` die URL des oben genannten Repositorys. Ist ein anderer Branch ausgecheckt, zuerst eigene Änderungen sichern und mit `git worktree list` prüfen, ob `organisation/resources` bereits einen Ordner hat. Einen bereits vorhandenen Organisationsworktree verwenden. Nur bei sauberem Arbeitsstand und noch nicht anderweitig ausgechecktem Organisationsbranch wechseln:

```powershell
git switch organisation/resources
```

Fachliche uncommittete Änderungen gezielt prüfen und committen oder separat sichern. Die aktuell veränderte `docs/.obsidian/workspace.json` ist eine Layoutdatei und wird in Abschnitt 4 behandelt; sie muss nicht in einen fachlichen Commit aufgenommen werden. Die folgenden Worktree-Erstellungen verändern diese Datei nicht.

Jetzt die Pfade für die folgenden Befehle setzen. Diese Variablen gelten in derselben PowerShell-Sitzung; bei einem neuen Terminal diesen Block im Organisationsordner erneut ausführen.

```powershell
$orgPath = (Get-Location).Path
$backendPath = Join-Path (Split-Path -Path $orgPath -Parent) 'Student-Dashboard-Backend'
$frontendPath = Join-Path (Split-Path -Path $orgPath -Parent) 'Student-Dashboard-Frontend'
git fetch origin
git branch -a
```

Nach erfolgreichem Fetch muss `remotes/origin/backend/main` sichtbar sein. Fehlt diese Referenz, erst Repository-URL, Berechtigung und Fetchfehler prüfen. Den Backendbranch nicht ersatzweise von `main` neu erstellen.

## 2. Codeworktree anlegen

Jede Person führt nur die Einrichtung ihres Bereichs aus. Zielordner dürfen noch nicht belegt sein. Falls der gewünschte Branch laut `git worktree list` bereits ausgecheckt ist, diesen Ordner verwenden und die erneute Erstellung überspringen.

### 2.1 Bestehenden Backendbranch übernehmen

Im Organisationsordner ausführen:

```powershell
Set-Location $orgPath
git branch --list backend/main
```

Ist die Ausgabe leer, den auf GitHub vorhandenen Backendbranch lokal übernehmen:

```powershell
git worktree add --track -b backend/main $backendPath origin/backend/main
```

Ist der lokale Branch `backend/main` bereits vorhanden und keinem anderen Worktree zugeordnet, stattdessen:

```powershell
git worktree add $backendPath backend/main
git -C $backendPath branch --set-upstream-to=origin/backend/main backend/main
```

Nach erfolgreicher Erstellung prüfen und aktualisieren:

```powershell
git -C $backendPath status --short --branch
git -C $backendPath pull --ff-only
git worktree list
```

Erwartet: eigener Ordner auf `backend/main`, Tracking zu `origin/backend/main`, Rust-Dateien unter `backend/`. Wenn der lokale Branch abweichende Commits enthält und der Pull stoppt, Abschnitt 9 verwenden.

### 2.2 Frontendbranch einmalig erstellen oder vorhandenen übernehmen

Vorher erneut aktualisieren und prüfen, damit ein inzwischen von der anderen Person angelegter Branch berücksichtigt wird:

```powershell
Set-Location $orgPath
git fetch origin
git branch -a --list frontend origin/frontend
```

**Wenn weder der lokale noch der Remote-Frontendbranch existiert**, genau einmal ausführen:

```powershell
git worktree add --no-track -b frontend $frontendPath origin/main
```

Nur wenn die Erstellung erfolgreich war, den neuen Branch veröffentlichen:

```powershell
git -C $frontendPath push -u origin frontend
```

`--no-track` verhindert hier, dass der neue Branch versehentlich `origin/main` als Upstream erhält. `push -u` verknüpft ihn anschließend mit `origin/frontend`.

**Wenn nur `origin/frontend` existiert**, stattdessen:

```powershell
git worktree add --track -b frontend $frontendPath origin/frontend
```

**Wenn `frontend` bereits lokal existiert und keinem Worktree zugeordnet ist**, stattdessen:

```powershell
git worktree add $frontendPath frontend
git -C $frontendPath branch --set-upstream-to=origin/frontend frontend
```

Die letzte Tracking-Zeile setzt einen vorhandenen Remote-Frontendbranch voraus. Wenn der lokale Branch noch nie veröffentlicht wurde, nach Prüfung seiner Commits stattdessen `git -C $frontendPath push -u origin frontend` verwenden.

Zum Abschluss:

```powershell
git -C $frontendPath status --short --branch
git -C $frontendPath pull --ff-only
git worktree list
```

## 3. Obsidian und VS Code zuordnen

1. In Obsidian **Ordner als Vault öffnen** wählen und `docs` innerhalb des Organisationsordners öffnen. Nicht den Repository-Hauptordner und keinen Codeworktree als Vault verwenden.
2. `Todos.base` öffnen und neben dem Editor sichtbar lassen. Die Aufgaben werden ausschließlich in diesem Vault bearbeitet.
3. In VS Code den eigenen Codeordner öffnen: `Student-Dashboard-Backend` bzw. `Student-Dashboard-Frontend`.
4. Für Aufgaben direkt in VS Code kann über **Datei → Ordner zum Arbeitsbereich hinzufügen** zusätzlich der `docs`-Ordner des Organisationsworktrees eingebunden werden. Bei Git-Aktionen dann bewusst das richtige Repository bzw. den richtigen Worktree auswählen.
5. Im Terminal vor Änderungen bei Bedarf `git branch --show-current` prüfen. Das Obsidian-Terminal bzw. das für Aufgaben verwendete Terminal bleibt im Organisationsordner.

Obsidian Git zeigt den Branch und Git-Status an. Automatische Pulls, Commits, Pushes, Pull beim Start und Backups nach Dateiänderungen bleiben deaktiviert. In seinen Einstellungen den Umfang auf den Vault begrenzen (`limitToVault: true`). Für die hier beschriebene Arbeitsweise Pull, Commit und Push im Terminal ausführen; keinen zusätzlichen automatischen Git-Sync einschalten.

Keinen zweiten Team-Sync über Obsidian Sync, ein geteiltes OneDrive-Verzeichnis oder einen anderen Dateisync für diese Arbeitskopien einrichten. Jede Person synchronisiert ihren eigenen Clone über GitHub.

## 4. Einmalige Bereinigung vor dem Regelbetrieb

### 4.1 Lokales Obsidian-Layout aus der Versionsverwaltung nehmen

Diese gemeinsame Änderung wird einmal von einer Person auf `organisation/resources` durchgeführt. Die andere übernimmt sie anschließend durch Pull. Obsidian vorher schließen, damit die Datei währenddessen nicht erneut geschrieben wird. Eigene fachliche Änderungen zuvor separat committen; für diesen Schritt sollen nur die Layoutänderung und bewusst vorgenommene Obsidian-Einstellungen offen sein.

Im Organisationsordner:

```powershell
Set-Location $orgPath
$layoutBackupPath = Join-Path ([System.IO.Path]::GetTempPath()) ('Student-Dashboard-workspace-' + [guid]::NewGuid().ToString() + '.json')
Copy-Item -LiteralPath 'docs/.obsidian/workspace.json' -Destination $layoutBackupPath
```

Die Datei `.gitignore` im Repository-Hauptordner anlegen bzw. ergänzen. Vorhandene Regeln erhalten; diese beiden Zeilen hinzufügen:

```gitignore
/docs/.obsidian/workspace.json
/docs/.obsidian/workspace-mobile.json
```

Danach die vorhandene Layoutdatei nur aus dem Git-Index nehmen; die Datei auf diesem Rechner bleibt erhalten:

```powershell
git rm --cached -- docs/.obsidian/workspace.json
git add -- .gitignore
```

Falls die Einstellung aus Abschnitt 3 geändert wurde, zusätzlich gezielt aufnehmen:

```powershell
git add -- docs/.obsidian/plugins/obsidian-git/data.json
```

Anschließend:

```powershell
git diff --cached
git commit -m "docs: keep Obsidian workspace layout local"
git pull --rebase
git push
```

Bei einem Konflikt nicht weiterpushen, sondern Abschnitt 9 verwenden. Die Sicherung liegt unter dem in `$layoutBackupPath` gespeicherten temporären Pfad. Auf dem zweiten Rechner ebenfalls vor dem ersten Pull Obsidian schließen und die eigene Layoutdatei extern sichern. Lokale Layoutänderungen nach der Sicherung mit `git restore -- docs/.obsidian/workspace.json` auf den letzten Commitstand setzen, dann aktualisieren. Beim Pull kann Git die bisher versionierte Layoutdatei entfernen. Nach dem Pull die eigene Sicherung zurück nach `docs/.obsidian/workspace.json` kopieren; sie ist nun ignoriert. Obsidian danach öffnen.

### 4.2 Rust-Buildausgaben auf dem Backendbranch bereinigen

Vor dem ersten Backend-PR nach `main`, einmal im Backendworktree:

```powershell
Set-Location $backendPath
git status --short --branch
git pull --ff-only
```

Andere Änderungen zunächst separat sichern oder committen. Die Root-`.gitignore` dieses Branches um folgende Zeilen ergänzen; vorhandene Regeln beibehalten:

```gitignore
/backend/target/
/docs/.obsidian/workspace.json
/docs/.obsidian/workspace-mobile.json
```

Die Layoutregeln werden hier zusätzlich aufgenommen, weil die `.gitignore` des Organisationsbranches nicht in die Codebranches gemergt wird. Die Regeln erreichen das Frontend später über `main`.

Danach:

```powershell
git rm -r --cached -- backend/target
git add -- .gitignore
git diff --cached --stat
git commit -m "chore: stop tracking Rust build artifacts"
git push
```

`--cached` lässt die lokalen Builddateien bestehen. `Cargo.toml`, `Cargo.lock` und `backend/src/` bleiben versioniert. Diese Bereinigung geht mit einem geprüften Backend-PR nach `main`; der Commit entfernt die Builddateien aus dem aktuellen Dateistand, nicht rückwirkend aus der gesamten Historie.

## 5. Einmalig Aufgaben und Board vorbereiten

Diese Änderungen werden einmal gemeinsam abgestimmt und von einer Person im Organisationsworktree umgesetzt. Vorher bei sauberem Arbeitsstand `git pull --ff-only` ausführen.

### 5.1 Vorlage erweitern

`templates/Task.md` in Obsidian öffnen. Das bestehende Frontmatter behalten und um folgende Eigenschaften ergänzen:

```yaml
bereich: Organisation
branch: organisation/resources
pull_request:
```

Die Anfangswerte passen für Organisationsaufgaben. Bei jeder neuen Backend- bzw. Frontendaufgabe `bereich` und `branch` gemeinsam anpassen. `verantwortlich` bleibt eine Liste. Für Bereich und Priorität die Schreibweisen aus dem Konzept verwenden.

### 5.2 Vorhandene Aufgabe ergänzen

In `tasks/README.md updaten.md`:

- `verantwortlich: [Kristian]` und den vorhandenen Status erhalten.
- `bereich: Organisation`, `branch: organisation/resources` sowie eine leere Eigenschaft `pull_request` ergänzen.
- `prioritaet: Gering` in `prioritaet: Niedrig` ändern.
- `phase` als Link auf `[[02 Problemstellung]]` vereinheitlichen.
- Im Text klären, welche README gemeint ist, und überprüfbare Abnahmekriterien eintragen. Bezieht sich die Aufgabe auf die Root-README des Produkts, stattdessen Bereich `Integration` und einen ausdrücklich gewählten Codebranch festlegen; die eigentliche README-Änderung geht dann per PR nach `main`.

### 5.3 Ansichten in Todos.base anlegen

Die vorhandene Ansicht `Sicht` in `Alle Aufgaben` umbenennen. Die drei bestehenden Grundfilter auf Ordner `tasks`, Projekt `Student Dashboard` und Typ `Aufgabe` erhalten. Danach die Ansicht duplizieren und zusätzliche Filter setzen:

| Ansichtsname | Zusätzlicher Filter in der Oberfläche |
| --- | --- |
| Backend | `bereich` ist gleich `Backend` |
| Frontend | `bereich` ist gleich `Frontend` |
| Organisation & Integration | Filtergruppe mit ODER: `bereich` ist `Organisation`, `bereich` ist `Integration` |
| Kristian | Listeneigenschaft `verantwortlich` enthält `Kristian` |
| Julian | Listeneigenschaft `verantwortlich` enthält `Julian` |

Alle Ansichten gruppieren nach `status`; Reihenfolge: **Backlog → Bereit → In Arbeit → Review → Erledigt**. Auf den Karten bzw. in einer zusätzlichen Tabellenansicht Bereich, Verantwortliche, Priorität, Branch und PR anzeigen. Die Grundfilter und jeder zusätzliche Ansichtsfilter werden zusammen angewendet. Leere Bereichsansichten sind korrekt, solange noch keine passenden Aufgaben existieren.

Wenn die installierte Obsidian-Version keine Kanban-Ansicht unterstützt, vorläufig Tabellenansichten mit denselben Filtern verwenden. Die Aufgaben bleiben dieselben Markdown-Dateien; Statusänderungen sind auch über die Eigenschaften möglich.

### 5.4 Einrichtung veröffentlichen

Im Organisationsordner nur die tatsächlich geänderten Einrichtungsdateien aufnehmen:

```powershell
Set-Location $orgPath
git add -- docs/templates/Task.md docs/Todos.base 'docs/tasks/README.md updaten.md'
git diff --cached
git commit -m "docs: configure shared task views and metadata"
git pull --rebase
git push
```

Die andere Person holt anschließend bei sauberem Arbeitsstand mit `git pull --ff-only` den neuen Vaultstand und prüft ihre persönliche Ansicht.

## 6. Täglicher Ablauf

### 6.1 Arbeitsbeginn

Im Organisationsordner:

```powershell
Set-Location $orgPath
git status --short --branch
git pull --ff-only
```

Im eigenen Codeordner, Beispiel Backend:

```powershell
Set-Location $backendPath
git status --short --branch
git pull --ff-only
git fetch origin
git merge --no-edit origin/main
```

Für Frontend denselben Block mit `$frontendPath` verwenden. Merges nur mit sauberem Arbeitsstand starten. Erzeugt der Main-Merge neue lokale Commits, den Codebranch anschließend pushen. Bei Konflikten Abschnitt 9 nutzen. Vor einer neuen Codeaufgabe ist dieser Abgleich Pflicht; bei einer gerade laufenden Aufgabe spätestens dann, wenn Änderungen der anderen Komponente benötigt werden.

### 6.2 Aufgabe übernehmen und Status teilen

In Obsidian die persönliche Ansicht öffnen. Eine Aufgabe aus `Bereit` wählen und auf `In Arbeit` setzen. Bei einer neuen Aufgabe unter `tasks/` über **Vorlage einfügen → Task** beginnen, Bereich, Branch, eine verantwortliche Person und Abnahmekriterien ausfüllen. Die Aufgabe vor Beginn der Umsetzung veröffentlichen.

Statusänderungen im Organisationsordner committen und pushen. Dieses vollständige Beispiel verwendet die bereits vorhandene Aufgabennotiz; bei einer anderen Aufgabe wird deren tatsächlicher Dateipfad gewählt:

```powershell
Set-Location $orgPath
git add -- 'docs/tasks/README.md updaten.md'
git diff --cached
git commit -m "docs: update README task progress"
git pull --rebase
git push
```

Nur ausführen, wenn die betreffende Notiz tatsächlich geändert wurde. Kein `git add .` verwenden: Das Repository enthält auch Dateien außerhalb des Vaults. Meldet der Pull offene Änderungen, diese zuerst einzeln prüfen und sichern bzw. in passende eigene Commits aufnehmen.

### 6.3 Implementieren und prüfen

Im eigenen Codeworktree arbeiten. Für Backendänderungen sind nach installierter Rust-Toolchain diese Prüfungen vorgesehen:

```powershell
Set-Location $backendPath
cargo fmt --manifest-path backend/Cargo.toml --check
cargo check --manifest-path backend/Cargo.toml
cargo test --manifest-path backend/Cargo.toml
```

Der frühere Hello-World-Stand wurde inzwischen auf Backend-Arbeitsbranches um Profilstruktur und einen lokalen HTTP-Server erweitert. Maßgeblich ist der tatsächlich übernommene Stand auf `backend/main`; historische Umsetzung und offene Prüfungen stehen in den Backendaufgaben. Ein erfolgreicher Testlauf ohne Testfälle ersetzt keine Prüfung einer neu implementierten Funktion. Mit Einführung der Backend-CI gelten zusätzlich die festgelegte Toolchain, Lockfileprüfung und Clippy nach [[CI-CD - Konzept#5. Qualitätsprüfungen]]; lokal dann dieselben Prüfungen wie in CI ausführen.

Für Frontendänderungen beim ersten Einrichten im Frontendworktree:

```powershell
Set-Location $frontendPath
npm --prefix frontend ci
```

Danach bei relevanten Änderungen:

```powershell
npm --prefix frontend run lint
npm --prefix frontend run typecheck
npm --prefix frontend run build
```

Diese Skripte sind im geprüften `frontend/package.json` vorhanden. Ein separates Testskript ist dort derzeit nicht definiert. Zusätzlich das geänderte Verhalten praktisch prüfen und bei Bedarf passende Tests ergänzen. Für Integrationstests muss der eigene Codebranch zuerst die benötigten geprüften Änderungen aus `main` enthalten.

Vor jedem Codecommit `git status`, `git diff` und die ausgewählten Dateien prüfen. Im VS-Code-Bereich **Quellcodeverwaltung** einzelne betroffene Dateien stagen, den staged Diff prüfen, committen und den eigenen Branch pushen. Aufgabenänderungen separat im Organisationsordner committen.

### 6.4 Arbeitsende

Codefortschritt committen und pushen; Aufgabenstatus, Blockaden und den nächsten Schritt im Vault aktualisieren und ebenfalls pushen. Unfertige Codecommits dürfen auf dem eigenen Entwicklungsbranch liegen, werden aber nicht als fertiges Ergebnis nach `main` gemergt. Ein Arbeitstag endet nicht automatisch mit `Review` oder `Erledigt`.

## 7. Pull Request und Review

1. Vor dem PR bei sauberem Arbeitsstand eigenen Remote-Branch aktualisieren, `origin/main` mergen und die relevanten Prüfungen durchführen. Danach den eigenen Branch pushen.
2. Auf GitHub einen Pull Request öffnen. Für Backend: [main ← backend/main](https://github.com/WH0999/Student-Dashboard/compare/main...backend/main). Für Frontend nach dessen Veröffentlichung: [main ← frontend](https://github.com/WH0999/Student-Dashboard/compare/main...frontend).
3. **base = main**, **compare = backend/main bzw. frontend** prüfen. Diff auf Fremdänderungen, Builddateien und Aufgaben-/Vaultkopien prüfen.
4. In der PR-Beschreibung Ziel, resultierendes Verhalten, durchgeführte Prüfungen und Einschränkungen nennen. Die Aufgabennotiz auf GitHub über `organisation/resources → docs → tasks` öffnen und ihre URL im PR hinterlegen. So verweist der PR auf die zentrale Aufgabe.
5. Die andere Person als Reviewer auswählen. PR-URL in der Aufgabeneigenschaft `pull_request` eintragen, Aufgabe auf `Review` setzen, diese Änderungen im Organisationsworktree committen und pushen.
6. Solange der PR offen ist, nur dazugehörige Korrekturen auf diesem Entwicklungsbranch committen. Der PR nimmt weitere Branchcommits automatisch auf.
7. Reviewer prüft Abnahmekriterien und Code. Prüfergebnisse im PR dokumentieren; nach Änderungen betroffene Prüfungen wiederholen und den neuesten Stand erneut prüfen.
8. Nach Zustimmung mit **Create a merge commit** mergen. **backend/main und frontend nicht löschen.** Für diese dauerhaften Branches keinen Squash- oder Rebase-Merge auswählen.
9. Im Vault Reviewnachweis und Merge vermerken, Aufgabe auf `Erledigt` setzen und committen/pushen. Bei einer Integrationsaufgabe müssen beide Komponenten und der gemeinsame Abnahmetest fertig sein.
10. Vor der nächsten Codeaufgabe den eigenen Entwicklungsbranch erneut mit `origin/main` abgleichen; die andere Person übernimmt den neuen Main-Stand ebenfalls vor ihrer nächsten abhängigen Tätigkeit.

Reine Organisationsaufgaben werden auf dem Organisationsbranch veröffentlicht und durch die andere Person geprüft. Reviewnachweis in der Aufgabennotiz dokumentieren; ohne nötige Codeänderung ist kein PR nach `main` erforderlich.

## 8. Beispiel: ein Feature über beide Komponenten

Für eine Stundenplananzeige werden drei verknüpfte Aufgaben angelegt:

| Aufgabe | Bereich / Branch | Erledigt, wenn |
| --- | --- | --- |
| BE-001 Stundenplan-Endpunkt | Backend / `backend/main` | Vereinbarte Antwort und Fehlerfälle implementiert, angemessen getestet, reviewed und nach `main` gemergt |
| FE-001 Stundenplan-Kachel | Frontend / `frontend` | Darstellung, Lade-/Fehlerzustände umgesetzt, mit vereinbartem API-Format geprüft und nach `main` gemergt |
| INT-001 Stundenplan integrieren | Integration / ausgewählter Codebranch | Frontend mit echter lokaler API geprüft, einschließlich freiem Tag und API-Fehler; nötige Korrekturen reviewed und gemergt |

Die Namen beschreiben ein Beispiel und legen noch keine vorhandenen Aufgaben oder Personenzuordnung fest. Zuerst API-Vertrag in [[03 Lösungskonzept]] abstimmen. Frontendarbeit darf mit vereinbarten Beispieldaten starten. Nach dem Backend-Merge aktualisiert der Frontendbranch `origin/main` und stellt auf die echte API um. Der erfolgreiche Mock ist kein Abschlussnachweis für die Integrationsaufgabe.

## 9. Häufige Probleme und konkrete Behebung

### Backendbranch ist lokal nicht sichtbar

Im Repository `git fetch origin` ausführen und `git branch -a` erneut prüfen. Ein auf GitHub vorhandener Branch muss nicht bereits als lokale Referenz existieren. Bei einer Fehlermeldung Repository-URL und GitHub-Zugriff klären; keinen Ersatzbranch aus einem anderen Stand erzeugen.

### Branch ist schon in einem Worktree ausgecheckt

`git worktree list` zeigt den Ordner. Diesen verwenden. Nicht mit `--force` denselben Branch ein zweites Mal auschecken. Ordner nicht im Explorer verschieben oder löschen; die Anleitung setzt die angelegten Pfade voraus.

### Push wird abgelehnt oder ff-only stoppt wegen unterschiedlicher Historie

Zuerst Arbeitsstand prüfen. Noch nicht committete fachliche Änderungen gezielt sichern bzw. committen. Danach im betroffenen Worktree:

```powershell
git fetch origin
git status --short --branch
git log --oneline --left-right 'HEAD...@{upstream}'
```

Auf `organisation/resources`, wenn die abweichenden eigenen Commits noch nicht veröffentlicht wurden:

```powershell
git pull --rebase
```

Auf `backend/main` bei abweichenden lokalen und Remote-Commits:

```powershell
git merge --no-edit origin/backend/main
```

Für Frontend entsprechend:

```powershell
git merge --no-edit origin/frontend
```

Nach erfolgreicher Integration betroffene Inhalte prüfen, nötige Codeprüfungen wiederholen und normal pushen. Bei unerwarteten fremden oder bereits veröffentlichten umgeschriebenen Commits erst gemeinsam die Historie klären. Kein Force-Push.

### Konflikt in einer Aufgabe oder einem Konzept

1. Mit `git status` die Konfliktdateien ermitteln und diese öffnen.
2. Beide Fassungen inhaltlich zusammenführen. Bei widersprüchlichem Aufgabenstatus die verantwortliche Person einbeziehen. Nur den vereinbarten Stand behalten und alle Konfliktmarker entfernen.
3. Jede bereinigte Datei einzeln in VS Code stagen oder mit `git add --` und ihrem konkreten Pfad aufnehmen.
4. Bei laufendem Rebase `git rebase --continue` ausführen; bei weiteren Konflikten wiederholen. Bei einem normalen Merge mit `git commit` den Merge abschließen.
5. Aufgabennotiz, Eigenschaften und Board prüfen. Bei Codekonflikten die betroffenen Prüfungen erneut ausführen; danach pushen.

Soll die Integration abgebrochen werden, nur den Befehl für die tatsächlich laufende Operation nutzen:

```powershell
# Während eines Rebase:
git rebase --abort
```

```powershell
# Während eines Merge:
git merge --abort
```

### Aufgabe fehlt in einer Ansicht

Im Organisationsordner den gemeinsamen Stand holen. Prüfen: Datei direkt unter `docs/tasks/`, `projekt: Student Dashboard`, `typ: Aufgabe`, korrekter Bereich, Verantwortliche als Liste und einer der fünf gültigen Statuswerte. Die Ansicht `Alle Aufgaben` zuerst kontrollieren. Das Board zeigt nur lokal vorhandene Notizen; ein nicht gepushter Stand auf dem anderen Rechner ist noch nicht verfügbar.

## 10. Einrichtung gemeinsam abnehmen

- [ ] Organisationsordner und Codeordner auf jedem Rechner dem richtigen Branch zugeordnet.
- [ ] Bestehenden Backendstand übernommen; Frontendbranch genau einmal angelegt und veröffentlicht.
- [ ] Obsidian öffnet jeweils `docs/` aus `organisation/resources`; VS Code den richtigen Codeworktree.
- [ ] Lokale Layoutdateien ignoriert; Rust-Buildausgaben vor dem ersten Backend-Merge aus dem Index genommen.
- [ ] Vorlage, vorhandene Aufgabe und persönliche Ansichten ergänzt und geteilt.
- [ ] Eine veröffentlichte Aufgabenänderung ist nach Pull auf dem zweiten Rechner sichtbar.
- [ ] Eine Codeaufgabe mit dokumentierten Prüfungen, Review und Merge nach `main` abgeschlossen.
- [ ] Beide Entwicklungsbranches können den gemeinsamen Main-Stand übernehmen.

## 11. Prüfung dieser Anleitung

Bei der ursprünglichen Erstellung am 24.10.2026 wurden Dokumentstruktur und interne Links geprüft. Die zentralen Git-Befehle wurden mit temporären lokalen Testrepositories und einem lokalen Bare-Repository als Remote erfolgreich durchgespielt: vorhandenen Backendbranch übernehmen, Frontend mit korrektem Upstream erstellen, Code über Main-Merges weitergeben, parallele Vaultcommits mit Rebase synchronisieren und eine geänderte Layoutdatei mit `git rm --cached` lokal erhalten.

Dieser Test hat die tatsächlichen Projektbranches und Worktrees nicht verändert. Die Obsidian-Oberfläche und die erst noch einzurichtenden Boardansichten wurden nicht praktisch geprüft. Die dokumentierten Codeprüfungen sind auszuführende Schritte; für die Erstellung dieser Anleitung wurden keine Cargo-, npm- oder Anwendungstests durchgeführt.

Die Aktualisierung am 25.10.2026 passt den dauerhaften Backendbranchnamen und die Verweise auf GitHub-Regeln/CI an. Die historischen Git-Tests wurden dabei nicht erneut ausgeführt; die neue CI und die Schutzregeln benötigen ihre eigene praktische Abnahme.
