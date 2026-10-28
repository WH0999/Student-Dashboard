---
projekt: Student Dashboard
typ: Anleitung
phase: Entwicklungssetup
status: Entwurf
verantwortlich: []
erstellt: 2026-10-25
tags:
  - github
  - branch-rules
  - ci-cd
---

# GitHub – Branch Rules und CI/CD Walkthrough

Diese Anleitung setzt [[CI-CD - Konzept]] für `WH0999/Student-Dashboard` um. `backend/main` als dauerhafter Backendbranch und GitHub Pro sind durch Kristian bestätigt. Branch Rules und CI wurden am 28.10.2026 gemeinsam eingeführt und abgenommen. Die folgenden Einrichtungsschritte bleiben als nachvollziehbarer Ablauf erhalten; die Desktop-Auslieferung ist noch nicht umgesetzt.

## Abschlussstand am 28.10.2026

- [[INT-002 Frontend-CI und PR-Vorlage einführen]], [[INT-003 Backend-CI integrieren]] und [[ORG-001 GitHub-Regeln aktivieren und prüfen]] sind erledigt; die Aufgaben enthalten PR-, Review- und Actions-Nachweise.
- Beide Rulesets sind aktiv. `CI gate` ist auf `main` Pflicht und verlangt erfolgreiche Frontend- und Backendjobs. Ein normaler Direktpush wurde mit `GH013` und PR-Pflicht abgelehnt.
- Frontend- und Backend-Negativtests, fehlende Zustimmung und das Verwerfen einer Zustimmung nach einem neuen Commit wurden geprüft. Die absichtlichen Fehler wurden vor dem Merge entfernt.
- [PR #11](https://github.com/WH0999/Student-Dashboard/pull/11) ist nach Julians Review integriert; die [Main-CI](https://github.com/WH0999/Student-Dashboard/actions/runs/40757029891) ist erfolgreich. `frontend` und `backend/main` wurden lokal und auf GitHub auf denselben Main-Commit `b11b312c0fd7cfbfab4e602ca1ccadcb9e6fc2eb` gebracht.
- Kristian bestätigte Julians zusätzliche Gesamtabnahme einschließlich Main-CI und Erhalt der dauerhaften Branches. [[INT-004 Desktop-Auslieferung und Releaseablauf umsetzen]] bleibt im Backlog.

Der Ausgangsstand vom 25.10.2026 beschreibt die Situation vor dieser Einführung und ist keine aktuelle Behauptung über fehlende Regeln oder Workflows.

## 1. Ausgangspunkt und Voraussetzungen

Stand der Prüfung: 25.10.2026. Repository privat, Eigentümer `WH0999`, Defaultbranch `main`; sechs Branches vorhanden und laut GitHub ungeschützt. Die Ruleset-Liste ist leer, der Main-Dateibaum enthält keine Actions-Workflows. Die grundlegenden Mergeoptionen sind eingeschaltet: Merge Commit, Squash und Rebase. Auto-Merge ist aus.

1. [Repositoryeinstellungen](https://github.com/WH0999/Student-Dashboard/settings) als Eigentümer öffnen.
2. Unter **Collaborators** kontrollieren, dass beide Teammitglieder mit ihren tatsächlichen Accounts Zugriff haben. Der Reviewer benötigt Schreibrechte oder höher, damit seine Zustimmung als Pflichtreview zählt. Julian benötigt für die tägliche Codearbeit keine Administratorrolle.
3. GitHub Pro ist bestätigt; Branch Rules lassen sich damit auch im privaten Repository erzwingen. Siehe [Verfügbarkeit von Rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets).
4. Bestehende Rulesets und klassische Branch-Protection-Regeln erneut ansehen, falls seit der Bestandsaufnahme etwas hinzugekommen ist. Keine überlappenden Regeln mit widersprüchlichen Vorgaben anlegen.
5. Branches nicht umbenennen, neu erstellen oder löschen: `backend/main` existiert bereits. Bestehende Arbeiten auf `backend/http` und `backend/profiles` vor ihrer Übernahme nach `backend/main` gemeinsam prüfen.

## 2. Mergeverfahren einstellen

Unter **Settings → General → Pull Requests**:

| Einstellung | Wert | Grund |
| --- | --- | --- |
| Allow merge commits | **An** | Dauerhafte Codebranches behalten ihre gemeinsame Historie |
| Allow squash merging | **Aus** | Bisher vereinbarter Mergeablauf verwendet Merge Commits |
| Allow rebase merging | **Aus** | Veröffentlichte Branchhistorie wird nicht umgeschrieben |
| Automatically delete head branches | **Aus** | `frontend` und `backend/main` werden weiterverwendet |
| Allow auto-merge | Zunächst **Aus** | Bewusster Merge nach Review und CI |
| Always suggest updating pull request branches, falls angeboten | Optional **An** | Erleichtert den Abgleich mit `main`; aktualisieren per Merge |

Diese Auswahl gilt für das ganze Repository. Sollte später für kurzlebige Featurebranches Squash gewünscht sein, muss das Mergekonzept vorher angepasst werden.

**Nicht einschalten:** `Require linear history`. Die Einstellung verbietet Merge Commits und widerspricht dem festgelegten Arbeitsablauf.

## 3. GitHub Actions vorbereiten

Unter **Settings → Actions → General**:

1. Actions zulassen. Für den Start **Allow WH0999, and select non-WH0999, actions and reusable workflows** wählen und **Allow actions created by GitHub** aktivieren. Den tatsächlichen Wortlaut der Oberfläche verwenden; er kann leicht abweichen.
2. Weitere fremde Actions nur einzeln freigeben, wenn der konkrete Workflow sie benötigt. Eine spätere Rust-Cache-Action muss beispielsweise zusätzlich zugelassen werden.
3. Actions im Implementierungs-PR auf vollständige Commit-SHAs festlegen. **Require actions to be pinned to a full-length commit SHA** aktivieren, sofern angeboten und alle vorhandenen Workflows dazu passen. Auch GitHub-eigene Actions benötigen dann vollständige SHAs.
4. Unter **Workflow permissions** die eingeschränkte Option **Read repository contents and packages permissions** wählen. Im CI-Workflow zusätzlich `permissions: contents: read` setzen.
5. **Allow GitHub Actions to create and approve pull requests** ausgeschaltet lassen. Die Codefreigabe erfolgt durch die andere Person.
6. **Artifact and log retention** zunächst auf 14 Tage begrenzen; normale CI-Artefakte können mit 7 Tagen kürzer aufbewahrt werden. Release-Dateien werden später getrennt als Release-Assets gesichert.
7. Bei Bedarf im Account die Actions-Nutzung und das Budget ansehen. Private Repositories haben planabhängige Kontingente; vor einer großen Betriebssystemmatrix den tatsächlichen Verbrauch prüfen.

Die Rechte- und SHA-Einstellungen sind in [GitHubs Actions-Einstellungen](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository) beschrieben.

## 4. Main-Schutz zunächst ohne Pflichtchecks aktivieren

Unter **Settings → Rules → Rulesets → New ruleset → New branch ruleset**:

| Feld / Regel | Einstellung |
| --- | --- |
| Ruleset name | `main-quality-gate` |
| Enforcement status | **Active** |
| Bypass list | **Leer**; keine dauerhafte Ausnahme für Admins oder Bots |
| Target branches | **Include by pattern → `main`** |
| Restrict deletions | **An** |
| Block force pushes | **An** |
| Require a pull request before merging | **An** |
| Required approvals | **1** |
| Dismiss stale pull request approvals when new commits are pushed | **An** |
| Require conversation resolution before merging | **An** |
| Allowed merge methods im Ruleset, falls angeboten | Nur **Merge** |
| Require status checks to pass | In diesem Schritt noch **Aus** |

Andere Optionen bleiben zunächst aus:

| Option | Warum zunächst aus? |
| --- | --- |
| Restrict updates | Würde Updates auf Bypassberechtigte begrenzen und kann den normalen Mergeablauf blockieren |
| Restrict creations | Für `main` kein zusätzlicher Nutzen; der Branch existiert bereits |
| Require linear history | Widerspricht Merge Commits |
| Require signed commits | Erst nach gemeinsam eingerichteter Signierung und geklärtem Umgang mit vorhandenen Commits einführen |
| Require review from Code Owners | Für zwei Personen reicht zunächst eine Zustimmung durch die andere Person; feste Einzelzuständigkeiten können Selbstreviewprobleme erzeugen |
| Require approval of the most recent reviewable push | Bei zwei Personen kann ein Korrekturpush des Reviewers den PR blockieren: Der Autor darf seinen eigenen PR nicht freigeben, der letzte Pusher darf die zusätzliche Freigabe nicht liefern. Stattdessen stale approvals verwerfen und neu reviewen |
| Require deployments to succeed before merging | Vor dem Merge gibt es noch keine verpflichtende Deploymentumgebung |
| Merge queue / verpflichtender Security-Scan | Für den ersten CI-Stand nicht erforderlich; später nur mit passendem Ablauf und verfügbaren Funktionen ergänzen |

Speichern. Ab jetzt benötigt ein normaler Main-Änderungsweg einen PR und eine Zustimmung. Ein Admin kann weiterhin die Regeln selbst ändern; eine leere Bypassliste verhindert die reguläre Ausnahme beim Merge, entzieht dem Eigentümer aber nicht die Verwaltung des Repositorys.

## 5. CI und PR-Vorlage über den Frontendbranch einführen

Diese Implementierung gehört auf `frontend`, nicht auf `organisation/resources`. Im Frontendworktree bei sauberem Arbeitsstand:

```powershell
git status --short --branch
git pull --ff-only
git fetch origin
git merge --no-edit origin/main
```

Jeden Befehl nur nach erfolgreichem vorherigem Schritt fortsetzen. Vorhandene Arbeiten und offene PRs beachten: keine unabhängige CI-Aufgabe in einen laufenden Feature-PR mischen.

Im Implementierungs-PR anlegen:

| Datei | Inhalt |
| --- | --- |
| `.github/workflows/ci.yml` | `pull_request` nach `main`, `push` nach `main`, optional `workflow_dispatch`; `Frontend checks` und auswertendes `CI gate` |
| `.github/pull_request_template.md` | Aufgabenlink, Verhalten, Prüfnachweise, bekannte Einschränkungen; technische Texte auf Englisch |
| Versionierte Node-Versionsdatei | Gemeinsam mit CI verwendete konkrete Node-Version |
| `.github/dependabot.yml` | Gruppierte Updates für npm und GitHub Actions, soweit gewünscht |

Die Jobbefehle und die Gatebedingungen stehen in [[CI-CD - Konzept#5. Qualitätsprüfungen]]. Die erste Einführungsstufe prüft zunächst das Frontend; der inzwischen eingeführte Backendjob gehört seit PR #11 ebenfalls zum Pflichtumfang. Das Gate muss jeden tatsächlich erforderlichen Job auswerten.

Für die PR-Vorlage diese Inhalte vorsehen:

- **Task:** GitHub-Link auf die maßgebliche Aufgabennotiz unter `organisation/resources/docs/tasks/`.
- **Behavior:** Was ändert sich für Nutzer oder Entwicklung?
- **Validation:** Tatsächlich ausgeführte Befehle, automatische Ergebnisse und nötige manuelle Prüfung.
- **Limitations:** Bekannte Einschränkungen und offene Abhängigkeiten.

Auf dem Implementierungsbranch installieren und prüfen, dann die ausgewählten Dateien committen und pushen. PR **base `main` ← compare `frontend`** öffnen und die andere Person reviewen lassen. Die neue Pipeline muss im PR erfolgreich laufen. Erst danach per **Create a merge commit** integrieren. Ein manuell gestarteter Workflow ist kein Ersatz für den PR-Lauf.

Die Einrichtung wird in [[INT-002 Frontend-CI und PR-Vorlage einführen]] nachgehalten. Nach dem Merge aktualisieren beide dauerhaften Codebranches ihren Stand aus `origin/main`.

## 6. CI als Mergevoraussetzung eintragen

Erst nachdem `CI gate` erfolgreich auf GitHub erschienen ist:

1. **Settings → Rules → Rulesets → main-quality-gate → Edit** öffnen.
2. **Require status checks to pass** aktivieren.
3. Den tatsächlich erzeugten Jobcheck **`CI gate`** auswählen. Nicht den Workflowtitel oder einen erst geplanten Namen frei erfinden. Fehlt der Check, zunächst den Workflowlauf und dessen Berechtigungen prüfen.
4. Wenn verfügbar, **GitHub Actions** als erwartete Quelle auswählen.
5. **Require branches to be up to date before merging** aktivieren.
6. Falls **Do not require status checks on creation** angeboten wird, keine zusätzliche Erstellungsausnahme für das Qualitätsgate einschalten.
7. Speichern und an einem neuen PR kontrollieren, dass Check und Review in der Mergebox als erforderlich erscheinen.

Keinen Pflichtworkflow durch `paths` oder `paths-ignore` ausblenden. Die späteren Backendprüfungen werden im selben Workflow an das bestehende Gate angeschlossen. Der Pflichtcheckname bleibt unverändert.

Wenn zwischen Review und Merge ein anderer PR nach `main` gelangt: eigenen Branch per Merge mit `origin/main` aktualisieren, pushen, neue CI abwarten und nötigenfalls erneut freigeben lassen. Nicht mit Rebase oder Force-Push aktualisieren. Die Auswirkungen von stale approvals und aktuellen Branchständen beschreibt [GitHub bei den Ruleset-Regeln](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets).

## 7. Dauerhafte Arbeitsbranches gegen Verlust schützen

Zweites **Branch ruleset** anlegen:

| Feld / Regel | Einstellung |
| --- | --- |
| Name | `persistent-branches` |
| Status | **Active** |
| Bypass list | Leer |
| Include by pattern | Drei einzelne Muster: `frontend`, `backend/main`, `organisation/resources` |
| Restrict deletions | **An** |
| Block force pushes | **An** |
| Require pull request / approvals / status checks | **Aus** |
| Restrict updates / linear history | **Aus** |

Exakte Namen verwenden. Kein allgemeines `backend/*` einsetzen: Die bestehenden Arbeitsbranches sollen nicht versehentlich dieselbe dauerhafte Löschsperre erhalten. Die Vorschau der tatsächlich betroffenen Branches vor dem Speichern prüfen.

Direkte Commits auf den Entwicklungsbranches sowie kleine Vault- und Statusänderungen bleiben damit möglich. Ein verpflichtender PR auf `organisation/resources` würde die bisherige direkte Obsidian-Arbeit ändern; das wird hier nicht eingeführt.

Die Regeln begrenzen keine Dateipfade und erzwingen keine Aufgabenzustände. Größere Konzeptänderungen brauchen weiterhin die dokumentierte Prüfung durch die andere Person. Auch „Autor mergt seinen freigegebenen PR selbst“ und „nur eine unabhängige Aufgabe pro Codebranch“ bleiben Teamregeln.

## 8. Backend anschließen

1. Unterschiede zwischen `backend/main`, `backend/http` und `backend/profiles` gemeinsam ansehen. Enthaltene Änderungen nicht blind doppelt übernehmen.
2. Vorhandene Bereinigung von `backend/target/` übernehmen und Vault-/Workspaceänderungen aus dem vorgesehenen Main-Diff entfernen. Ursprüngliche Arbeiten und Nachweise erhalten.
3. Aktuellen `origin/main` in `backend/main` integrieren; damit kommt die CI-Konfiguration auf den Backendbranch.
4. Backendjob, Rust-Toolchainfestlegung und echte erste Tests im Backend-PR ergänzen. `CI gate` muss nun Frontend und Backend verlangen.
5. PR **base `main` ← compare `backend/main`** öffnen. Für die neue Pipeline beide Jobresultate ausdrücklich prüfen; Änderungen an der CI selbst gehören zum Review.
6. Nach grünem Gate und Zustimmung per Merge Commit integrieren. Anschließend `frontend` mit dem neuen `origin/main` abgleichen.

Aufgabe: [[INT-003 Backend-CI integrieren]]. Rust-Tests für neue Fachfunktionen werden anschließend laufend erweitert. Ein Build des HTTP-Gerüsts ist noch kein fertiger Stundenplan- oder SQLite-Nachweis.

## 9. Releases vorbereiten

Für den jetzigen Stand werden noch keine Produktionssecrets oder Pflichtdeployments eingerichtet. Zuerst [[INT-004 Desktop-Auslieferung und Releaseablauf umsetzen]] abarbeiten:

1. Zielplattform bestätigen; Vorschlag Windows x64.
2. Rust-Binary in Electron paketieren, Start/Stop und Bereitschaft prüfen, SQLite benutzerspezifisch speichern.
3. Platzhalter in App-ID, Produktname und Updatekonfiguration ersetzen bzw. entfernen.
4. Paketworkflow für einen explizit gewählten, erfolgreich geprüften Main-Commit einführen. Paketbau führt `--publish never` aus.
5. Versionierten Kandidaten samt SHA und Prüfsummen auf einem sauberen Zielsystem prüfen und die zweite Person freigeben lassen.
6. Tag und GitHub-Release für genau diesen Stand bewusst erstellen; die bereits geprüften Dateien hochladen.

Für Release-Tags kann später ein eigenes **Tag ruleset** mit Muster `v*`, **Restrict updates** und **Restrict deletions** ohne regulären Bypass angelegt werden. **Restrict creations** bleibt aus, solange das Team Tags manuell erstellt. Die Regel schützt bestehende Versionen vor Verschieben/Löschen; sie prüft keine Versionssyntax, Main-Zugehörigkeit oder Freigabe.

Ein optionales Environment `release` kann in Pro für Secrets und erlaubte Deploymentrefs verwendet werden. **Required reviewers** sind bei diesem privaten Pro-Repository keine verfügbare technische Zweitfreigabe; diese Grenze ist im [[CI-CD - Konzept#8. Releaseablauf]] berücksichtigt. Die erste Veröffentlichung bleibt deshalb eine bewusste Teamhandlung mit dokumentiertem Nachweis.

## 10. Einrichtung gemeinsam abnehmen

Diese Prüfungen werden in einem eigenen Test-PR bzw. mit einem lokalen Testcommit durchgeführt, nicht durch absichtliches Beschädigen von `main`:

| Prüfung | Erwartetes Ergebnis |
| --- | --- |
| Normaler Direktpush eines Testcommits nach `main` | GitHub weist die Änderung wegen PR-Pflicht zurück |
| PR mit absichtlichem Typ- oder Lintfehler | `Frontend checks` und `CI gate` rot, Merge gesperrt |
| Fehler korrigiert, aber keine Zustimmung | CI grün, Merge wegen fehlendem Review weiter gesperrt |
| Andere Person stimmt zu | Merge möglich, wenn Main-Stand aktuell und Diskussionen gelöst |
| Neuer fachlicher Commit nach Zustimmung | Alte Zustimmung verworfen; neuer CI-Lauf und neue Prüfung erforderlich |
| Zweiter PR wurde zuerst gemergt | Veralteter Branch benötigt Main-Aktualisierung und neue Prüfungen |
| Erfolgreicher Merge | Main-CI startet; `frontend` und `backend/main` bleiben bestehen |
| Gewöhnlicher Push auf `organisation/resources` | Kleine Aufgabenänderung weiter möglich |
| Regelvorschau für dauerhafte Branches | Genau die drei vorgesehenen Branches erfasst; kein absichtliches Löschen oder Force-Pushen zur Probe nötig |
| Nach Backendintegration | Defekter Backendtest blockiert das Gate ebenso wie ein Frontendfehler |

Den Direktpush-Test nur mit einem entbehrlichen Testcommit und der konkreten Erwartung einer Ablehnung durchführen. Wird er unerwartet angenommen, Einstellung korrigieren und den Testcommit per regulärem Revert-PR zurücknehmen; keine Historie umschreiben. Die übrigen Fehler werden vor dem Merge im Test-PR korrigiert oder der PR wird geschlossen.

Datum, Prüfer, PR-/Actions-Links, Rulesetnamen und Ergebnis in [[ORG-001 GitHub-Regeln aktivieren und prüfen]] dokumentieren. Erst dann die Einrichtung als erledigt markieren.

## 11. Alltag nach der Einführung

1. Vault und eigenen Codebranch aktualisieren; `origin/main` vor einer neuen Codeaufgabe integrieren.
2. Aufgabe im Vault übernehmen und implementieren. Lokal dieselben Prüfungen wie in CI verwenden.
3. PR nach `main` öffnen, Aufgabenlink eintragen und CI abwarten.
4. Andere Person prüft den aktuellen Diff und stimmt zu. Rückfragen lösen; nach Änderungen neu prüfen.
5. Autor mergt mit **Create a merge commit**. Main-CI beobachten, Aufgabe mit Nachweisen abschließen.
6. Beide Codebranches vor ihrer nächsten Aufgabe wieder mit `origin/main` aktualisieren.

Praktische Grenze: Ein Ruleset mit selbst gepflegten Pflichtchecks schützt gegen versehentliche Umgehung, beweist aber nicht, dass eine im selben PR geänderte Pipeline noch alles korrekt prüft. Änderungen an `.github/`, Buildskripten und Gatebedingungen deshalb ausdrücklich im Review ansehen. Der Repositoryeigentümer behält die Möglichkeit, Regeln zu verwalten.
