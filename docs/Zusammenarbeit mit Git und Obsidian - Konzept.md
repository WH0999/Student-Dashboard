---
projekt: Student Dashboard
typ: Konzept
phase: Entwicklungssetup
status: Festgelegt
verantwortlich:
  - Kristian
erstellt: 2026-10-24
tags:
  - projektverwaltung
  - git
  - zusammenarbeit
---

# Zusammenarbeit mit Git und Obsidian – Konzept

Dieses Dokument legt die Arbeitsweise für unsere parallele Entwicklung fest. Die Befehle und Einrichtungsschritte stehen in [[Zusammenarbeit mit Git und Obsidian - Anleitung]]. Für Aufgabenstruktur und Board gilt ergänzend [[Kanban Konzept]]. Bei der Branch- und Synchronisationsstrategie gilt dieses Dokument.

## 1. Geprüfter Ausgangsstand

Stand der GitHub-Prüfung: **24.10.2026**. Repository: [WH0999/Student-Dashboard](https://github.com/WH0999/Student-Dashboard).

| Branch | Geprüfter Inhalt | Rolle im weiteren Ablauf |
| --- | --- | --- |
| `main` | React-/Electron-Projekt unter `frontend/`, gemeinsame `README.md` | Integrierter und geprüfter Entwicklungsstand |
| `backend` | Stand von `main` plus Rust-Grundgerüst unter `backend/`; `main.rs` enthält bisher Hello World | Bestehender, dauerhaft verwendeter Backendbranch |
| `organisation/resources` | Vault unter `docs/` mit Phasen, Konzepten, `Todos.base`, `templates/Task.md`, `tasks/` und Ressourcen; außerdem historischer Codebestand | Gemeinsame Aufgabenplanung und Projektdokumentation |
| `frontend` | Noch nicht vorhanden | Einmalig von aktuellem `origin/main` anlegen |

Der Backendbranch liegt einen Commit, der Organisationsbranch neun Commits vor dem geprüften `main`; beide enthalten dessen aktuellen Stand. Geprüfte Commitstände: `main` = `2e01cc0`, `backend` = `4225e0c`, `organisation/resources` = `1b84f53`.

Weitere Feststellungen:

- GitHub lieferte keine bestehenden Pull Requests zurück. Im geprüften Dateibaum liegt keine GitHub-Actions-Workflowdatei.
- Die Branchliste kennzeichnet die drei vorhandenen Branches als ungeschützt. Die unten definierten Reviewregeln sind Teamregeln; ihre technische Erzwingung wurde nicht eingerichtet oder geprüft.
- Der Backendbranch versioniert bereits Dateien aus `backend/target/`. Vor seinem ersten Merge nach `main` werden diese aus der Versionsverwaltung genommen.
- Der Vault versioniert `docs/.obsidian/workspace.json`. Diese lokale Layoutdatei wird künftig nicht gemeinsam gepflegt.
- Obsidian Git ist installiert; automatische Pulls, Commits und Pushes sind derzeit deaktiviert. `limitToVault` ist derzeit `false`.
- Lokal fehlte die Referenz `origin/backend`, obwohl der Branch auf GitHub existiert. Vor der Einrichtung ist deshalb ein `git fetch origin` nötig.

Diese Bestandsaufnahme beschreibt den Zeitpunkt der Prüfung. Spätere Änderungen werden mit `git fetch origin` und einem Blick auf GitHub geprüft.

## Aktualisierung am 25.10.2026

Die Bestandsaufnahme oben bleibt als historischer Prüfstand erhalten. Inzwischen existieren `backend/main`, `backend/http`, `backend/profiles`, `frontend`, `main` und `organisation/resources`. Kristian hat `backend/main` als dauerhaften Backendbranch und GitHub Pro bestätigt. Die laufenden Arbeitsregeln unten verwenden deshalb `backend/main`; ein zusätzlicher Branch `backend` wird nicht angelegt.

Die aktuelle GitHub-Prüfung meldet alle sechs Branches als ungeschützt und eine leere Ruleset-Liste. Branch Rules, Pflichtchecks und Desktop-Auslieferung werden in [[CI-CD - Konzept]] und [[GitHub - Branch Rules und CI-CD Walkthrough]] konkretisiert. Diese Ergänzung dokumentiert die geplante Einführung, keine bereits aktivierten Regeln. Aufgaben und Board wurden inzwischen ergänzt; aktuelle Implementierungsstände stehen in den jeweiligen Aufgaben.

## 2. Grundentscheidung: ein Repository, getrennte Arbeitsordner

Jede Person hält den Organisationsbranch und ihren Entwicklungsbranch gleichzeitig in getrennten Git Worktrees geöffnet. Ein Worktree ist ein zusätzlicher Arbeitsordner desselben lokalen Repositorys mit eigenem ausgecheckten Branch.

```text
Student-Dashboard/             organisation/resources → Obsidian: docs/
Student-Dashboard-Backend/     backend/main           → VS Code
Student-Dashboard-Frontend/    frontend               → VS Code
```

Jede Person benötigt nur den Organisationsordner und ihren eigenen Codeordner. Wer beide Komponenten gemeinsam startet oder prüft, kann zusätzlich den anderen Codeworktree anlegen. Auf verschiedenen Rechnern darf derselbe Branch jeweils ausgecheckt sein; innerhalb eines lokalen Repositorys wird jeder Branch nur einem Worktree zugeordnet.

Der Branchname begrenzt die sichtbaren Dateien nicht: Auch der Backendworktree enthält den auf diesem Branch vorhandenen Frontendcode. Bearbeitet werden die Dateien der gewählten Aufgabe.

**Die Aufgaben bleiben sichtbar, weil Obsidian dauerhaft den Organisationsworktree öffnet.** Aufgaben werden weder in die Entwicklungsbranches kopiert noch durch Merges des Organisationsbranches aktuell gehalten. Jeder Rechner hat seine eigene Kopie; aktuelle gemeinsame Änderungen werden durch Push und Pull ausgetauscht.

## 3. Zuständigkeit der Branches und Dateien

| Inhalt | Maßgeblicher Branch | Bearbeitung |
| --- | --- | --- |
| Aufgaben, Status, Verantwortliche, Prioritäten, Board | `organisation/resources` | Ausschließlich im Vault des Organisationsworktrees |
| Phasennotizen, Architekturentscheidungen, vereinbarte API-Schnittstelle, Projektressourcen | `organisation/resources` | Im selben Vault; fachliche Änderungen gemeinsam abstimmen |
| Rust-Code, Cargo-Dateien, Backendtests | `backend/main` | Im Backendworktree |
| React-/Electron-Code, Frontendtests, Frontendkonfiguration | `frontend` | Im Frontendworktree |
| Gemeinsame Root-Dateien wie `README.md` und `.gitignore` | Über den zur Aufgabe passenden Codebranch nach `main` | Aufgabe weist genau eine verantwortliche Person aus |
| Integrierter Produktstand | `main` | Änderungen über geprüfte Pull Requests |

Der historisch vorhandene Code auf `organisation/resources` dient nicht als Entwicklungsgrundlage. Auch die Root-README auf diesem Branch ist keine zweite gepflegte Produktdokumentation. Code und Root-README werden dort nicht parallel weiterentwickelt.

Wir mergen `organisation/resources` weder in `backend/main`, `frontend` noch in `main`. Ebenso wird `main` nicht routinemäßig in den Organisationsbranch gemergt. So bleibt der Vault unabhängig vom Produktcode. Eine spätere Abgabekopie der Dokumentation wird bei Bedarf gezielt aus dem Vault erstellt und als eigene Aufgabe behandelt.

## 4. Aufgabenmodell und persönliche Ansichten

Eine Aufgabe entspricht einer Markdown-Datei direkt unter `docs/tasks/`. Checklisten darin sind Unteraufgaben. `Todos.base` zeigt dieselben Dateien; es gibt keine zweite Statuspflege in GitHub Issues oder Projects. GitHub dient für Code, Pull Requests und Reviews.

Für neue Aufgaben gilt:

| Eigenschaft | Festlegung |
| --- | --- |
| `projekt` | `Student Dashboard` |
| `typ` | `Aufgabe` |
| `phase` | Link auf die passende Phasennotiz |
| `status` | Genau einer der fünf unten definierten Zustände |
| `verantwortlich` | Liste; ab `Bereit` genau eine Person: `Kristian` oder `Julian` |
| `bereich` | `Backend`, `Frontend`, `Organisation` oder `Integration` |
| `branch` | `backend/main`, `frontend` oder `organisation/resources`; bezeichnet den Implementierungsbranch, nicht den Speicherort der Aufgabe |
| `prioritaet` | `Hoch`, `Mittel` oder `Niedrig` |
| `faellig` | Nur bei vereinbartem Termin setzen |
| `pull_request` | URL des zugehörigen Code-PRs; bis zu dessen Erstellung leer; bei mehreren PRs Links im Text ergänzen |

Jede Aufgabe beschreibt Ziel, Abnahmekriterien und bei Bedarf Abhängigkeiten. Für die Umsetzung wird ein stabiler Dateiname gewählt, beispielsweise `BE-001 API-Grundgeruest.md`. Die Kürzel `BE`, `FE`, `ORG` und `INT` bezeichnen den Bereich; die nächste freie Nummer wird nach Aktualisierung des Vaults vergeben. Veröffentlichte Aufgabennamen werden möglichst beibehalten, damit PR-Links gültig bleiben.

Die konkrete Personenzuordnung zu Backend und Frontend wird pro Aufgabe festgelegt. Aus dem Branchbestand wird keine bisher nicht vereinbarte Rollenverteilung abgeleitet.

Vorgesehene Ansichten derselben `Todos.base`:

| Ansicht | Zusätzlicher Filter |
| --- | --- |
| Alle Aufgaben | Keiner |
| Backend | `bereich` ist `Backend` |
| Frontend | `bereich` ist `Frontend` |
| Organisation & Integration | `bereich` ist `Organisation` oder `Integration` |
| Kristian | `verantwortlich` enthält `Kristian` |
| Julian | `verantwortlich` enthält `Julian` |

Alle Ansichten behalten die Grundfilter auf Ordner `tasks`, Projekt und Typ sowie die Gruppierung nach `status`. Persönliche Ansichten zeigen auch erledigte Aufgaben; für die Tagesarbeit kann zusätzlich nach offenen Zuständen gefiltert werden. Aufgaben erscheinen nach ihrem Inhalt und ihrer Zuordnung, unabhängig vom geöffneten Codebranch.

Die Eigenschaften und Ansichten sind mit diesem Konzept festgelegt. Vorlage und Base wurden inzwischen erweitert; die Anleitung beschreibt die Einrichtung und die Aufgaben enthalten den aktuellen Bearbeitungsstand. Bereich, Branch und tatsächliche Verantwortlichkeit werden pro Aufgabe gepflegt.

## 5. Status und Definition of Done

| Status | Bedeutung und Voraussetzung |
| --- | --- |
| Backlog | Idee oder Aufgabe ist erfasst; Details und Zuständigkeit dürfen noch offen sein. |
| Bereit | Ziel, überprüfbare Abnahmekriterien, Bereich, Branch, Priorität und eine verantwortliche Person sind gesetzt. Nötige Vorarbeiten sind erledigt oder ein ausdrücklich vereinbarter Mock ermöglicht den Start. |
| In Arbeit | Verantwortliche Person hat begonnen. Pro Person höchstens eine Aufgabe gleichzeitig in diesem Zustand. |
| Review | Ergebnis ist zur Prüfung veröffentlicht. Bei Code sind PR-URL und Prüfergebnisse eingetragen; bei Dokumentation ist der Stand auf dem Organisationsbranch gepusht. |
| Erledigt | Abnahmekriterien sind erfüllt, Prüfung durch die andere Person ist dokumentiert und erforderliche Code-PRs sind nach `main` gemergt. Reine Organisationsaufgaben benötigen keinen Code-PR. |

Für Code gilt zusätzlich: Änderungen bauen, passende vorhandene Prüfungen laufen erfolgreich, neue Funktionalität erhält angemessene Tests, bekannte Einschränkungen sind dokumentiert und die betroffene Dokumentation ist aktuell. Bei komponentenübergreifenden Änderungen ist die Integration geprüft.

**Blockaden:** Wir führen keinen zusätzlichen Status ein. Noch nicht bearbeitete Aufgaben bleiben im Backlog, laufende Aufgaben behalten `In Arbeit` und erhalten einen Abschnitt `Blockade` mit Ursache, zuständiger Person und nächstem Schritt. Erst nach dokumentierter Unterbrechung darf die Person eine andere Aufgabe beginnen; die pausierte Aufgabe geht zurück ins Backlog. So bleiben Status und tatsächliche Arbeit nachvollziehbar.

## 6. Verbindlicher Ablauf pro Aufgabe

1. **Aktualisieren:** Im Organisationsworktree den gemeinsamen Stand holen; im eigenen Codeworktree den eigenen Remote-Branch aktualisieren und vor Beginn einer neuen Codeaufgabe `origin/main` integrieren.
2. **Auswählen:** Eigene Ansicht öffnen, Aufgabe aus `Bereit` wählen und Kriterien sowie Abhängigkeiten lesen. Schnittstellenänderungen vor Implementierungsbeginn gemeinsam im Vault festlegen.
3. **Übernehmen:** Aufgabe auf `In Arbeit` setzen und diesen Status committen und pushen. Erst damit ist die Übernahme für die andere Person sichtbar.
4. **Umsetzen:** Im zuständigen Codeworktree entwickeln. Vaultänderungen im Organisationsworktree pflegen. Zusammengehörige Änderungen in verständlichen Commits festhalten.
5. **Prüfen und veröffentlichen:** Passende Prüfungen ausführen, Ergebnis festhalten, Codebranch pushen und einen PR nach `main` öffnen. PR enthält Aufgabenlink, Verhalten, Prüfungen und bekannte Einschränkungen.
6. **Review anfordern:** Aufgabe um PR-URL und Prüfergebnisse ergänzen, auf `Review` setzen und pushen. Die andere Person prüft Code und Kriterien; Änderungen gehen als weitere Commits auf denselben Branch.
7. **Abschließen:** Reviewer bestätigt das Ergebnis. Code-PR mit `Create a merge commit` nach `main` übernehmen. Danach Aufgabe mit Reviewnachweis auf `Erledigt` setzen und pushen. Bei Organisationsaufgaben reicht der geprüfte, gepushte Dokumentationsstand.
8. **Nächste Aufgabe vorbereiten:** Beide Entwicklungsbranches übernehmen den aktuellen `origin/main` spätestens vor ihrer nächsten Codeaufgabe. Bei direkt benötigten Schnittstellenänderungen erfolgt dies sofort.

Ein PR enthält eine zusammenhängende Aufgabe oder ein gemeinsam vereinbartes Paket. Solange ein PR auf `backend/main` oder `frontend` offen ist, werden keine unabhängigen Folgeaufgaben auf diesem Branch begonnen: Jeder weitere Commit würde sonst ebenfalls Teil dieses PRs.

## 7. Zusammenarbeit zwischen Backend und Frontend

Die vereinbarte API steht im Vault, zunächst in [[03 Lösungskonzept]]. Für jede betroffene Funktion werden Request, Response, Fehlerfälle und ein Beispiel gemeinsam abgestimmt.

Bei einem Feature über beide Komponenten werden getrennte Backend- und Frontendaufgaben angelegt und gegenseitig verlinkt. Eine Integrationsaufgabe beschreibt den gemeinsamen Abnahmetest. Das Frontend darf mit vereinbarten Beispieldaten beginnen; ein Mock allein erfüllt die Integration nicht.

Änderungen aus dem anderen Bereich kommen über `main`: zuerst dessen geprüften PR mergen, dann im eigenen Codebranch `origin/main` mergen. Direkte routinemäßige Merges zwischen `backend/main` und `frontend` entfallen. Dadurch bleibt klar, welche Änderungen gemeinsam geprüft wurden.

## 8. Synchronisation und Konflikte

- Zu Arbeitsbeginn, vor Bearbeitung einer gemeinsamen Notiz und vor jedem Push synchronisieren. Nach veröffentlichten Status- oder Schnittstellenänderungen holt die andere Person den Stand vor ihrer nächsten abhängigen Tätigkeit.
- Standard ist `git pull --ff-only` für den eigenen Remote-Branch. Der Befehl stoppt bei auseinanderlaufender Historie; er löst Konflikte nicht automatisch.
- Auf `backend/main` und `frontend` integrieren wir gemeinsame neue Commits durch Merge, einschließlich `origin/main`. Veröffentlichte Entwicklungshistorie wird nicht rebased und nicht mit Force-Push überschrieben.
- Auf `organisation/resources` dürfen ausschließlich eigene, noch nicht gepushte Commits mit `git pull --rebase` auf den aktuellen Remote-Stand gesetzt werden. Danach normal pushen. Diese Ausnahme hält häufige kleine Aufgabenänderungen übersichtlich.
- Eine konkrete Aufgabennotiz wird vorrangig durch ihre verantwortliche Person gepflegt. Der Reviewer ergänzt den Reviewnachweis nach vorheriger Aktualisierung. Gemeinsame Konzepte werden vor gleichzeitiger Bearbeitung kurz abgestimmt.
- Es laufen keine automatischen Git-Schreiboperationen im Hintergrund. Obsidian Git wird in dieser Arbeitsweise als Anzeige verwendet; Pull, Commit und Push erfolgen bewusst über das Terminal.
- Obsidian Sync oder ein anderer Dateisync wird nicht zusätzlich für denselben Vault als Team-Synchronisation verwendet. Jeder Rechner hat einen eigenen Clone mit eigenen Worktrees. Den bestehenden OneDrive-Pfad nicht als gemeinsam bearbeiteten Git-Arbeitsordner verwenden; neue Clones möglichst außerhalb dateisynchronisierter Ordner ablegen.

## 9. Review- und Merge-Regeln

`main` erhält Code ausschließlich über Pull Requests. Autor und Reviewer sind die beiden unterschiedlichen Teammitglieder. Die Person, die den PR erstellt hat, führt ihn nach Zustimmung zusammen; die Zustimmung und relevante Prüfungen sind im PR sichtbar.

Für die dauerhaften Branches `backend/main` und `frontend` verwenden wir **Merge Commits**, keinen Squash- oder Rebase-Merge. Damit bleibt die gemeinsam verwendete Historie erhalten. Nach dem Merge werden die Branches weiterverwendet und nicht gelöscht. Die technische Erzwingung wird nach [[GitHub - Branch Rules und CI-CD Walkthrough]] eingerichtet und separat abgenommen; diese Dokumentation allein aktiviert keine Regel.

Kleine Aufgaben- und Statusänderungen gehen direkt auf `organisation/resources`. Größere Konzept- und Schnittstellenänderungen brauchen die dokumentierte Zustimmung der anderen Person, bevor sie als erledigt gelten. Im Organisationsbranch werden nur Vaultdateien und unmittelbar dafür nötige Repositorykonfiguration geändert.

Lokale Layoutdateien, Zugangsdaten, Abhängigkeiten und Buildausgaben gehören nicht in fachliche Commits. Gemeinsam benötigte Obsidian-Konfiguration wie die Vorlagenordner-Einstellung bleibt versioniert.

## 10. Einführung und Umsetzungsgrenze

Die Anleitung wird in dieser Reihenfolge umgesetzt:

1. Bestehende lokale Änderungen sichern und vorhandene Worktrees prüfen.
2. Remote-Referenzen aktualisieren und Organisationsordner fest zuordnen.
3. Bestehende dauerhafte Branches `backend/main` und `frontend` als Codeworktrees verwenden; bereits eingerichtete Worktrees übernehmen.
4. Obsidian und VS Code auf die richtigen Ordner ausrichten.
5. Lokale Obsidian-Layoutdateien aus der Versionsverwaltung nehmen und den Backend-Buildordner auf dem Backendbranch bereinigen.
6. Vorlage, vorhandene Aufgaben und Boardansichten entsprechend diesem Konzept ergänzen.
7. Eine Aufgabe vollständig von `Bereit` bis `Erledigt` durchspielen und auf dem zweiten Rechner die Sichtbarkeit prüfen.

Mit dem Ablegen von Konzept und Anleitung wurden keine Branches oder Worktrees angelegt, keine GitHub-Einstellungen geändert, keine Commits erstellt und keine Änderungen gepusht. Die Einrichtungsschritte sind getrennt vom geprüften Ausgangsstand beschrieben.
