---
projekt: Student Dashboard
typ: Anleitung
phase: Entwicklungssetup
status: Bereit
verantwortlich: []
erstellt: 2026-10-25
tags:
  - projektverwaltung
  - obsidian
  - zusammenarbeit
---

# Obsidian – Einstieg für Julian

In Obsidian verwalten wir Aufgaben und Projektnotizen. Ein **Vault** ist der Ordner mit diesen Dateien und den Obsidian-Einstellungen. Deinen Backendcode bearbeitest du weiterhin in VS Code.

## 1. Organisationsordner einrichten

Öffne PowerShell im Hauptordner deines bestehenden Backend-Repositorys:

```powershell
git fetch origin
git worktree list
```

Falls `organisation/resources` bereits einen eigenen Arbeitsordner hat, verwende dessen `docs`-Unterordner und gehe zu Schritt 2. Sonst führe aus:

```powershell
git worktree add ../Student-Dashboard-Organisation organisation/resources
```

Nur bei erfolgreicher Erstellung anschließend aktualisieren:

```powershell
git -C ../Student-Dashboard-Organisation pull --ff-only
```

Der zusätzliche Ordner liegt neben deinem bisherigen Projektordner. Deine vorhandenen Backendbranches bleiben dein Arbeitsbereich für Code. Einen neuen Branch namens `backend` brauchst du nicht. Bei Fehlermeldungen anhalten und Kristian die Ausgabe schicken.

## 2. Obsidian öffnen

1. [Obsidian installieren](https://obsidian.md/download), falls es fehlt. Für das Kanbanboard Version 1.14 oder neuer verwenden.
2. **Ordner als Vault öffnen** wählen und **`Student-Dashboard-Organisation/docs`** auswählen. Bei vorhandenem Organisationsworktree entsprechend dessen `docs` öffnen.
3. **Vorlagen** und **Bases** aktivieren. Den Vorlagenordner auf `templates` setzen. Bei Bedarf das Community-Plugin **Git** lokal installieren und wie in [[Git und Obsidian - Anleitung]] einrichten.
4. Links **`Organisation/Todos.base`** öffnen und oben die Ansicht **Julian** auswählen.

Vorlagen und Ansichten sind schon eingerichtet. Unter **Julian** erscheinen dir zugewiesene Aufgaben; unter **Alle Aufgaben** siehst du das gesamte Board. Eine leere persönliche Ansicht ist anfangs normal.

## 3. Aufgabe erstellen

1. Im Board auf das **Plus in Backlog** klicken und die neue Notiz öffnen.
2. Einen Dateinamen vergeben; bei `Unbenannt` links im Dateibaum rechtsklicken → **Umbenennen**.
3. **Strg + P → Vorlage einfügen / Templates: Insert template → Task** wählen. Das Plus allein fügt die vollständige Vorlage noch nicht ein.
4. Die Eigenschaften oben anpassen:

| Eigenschaft | Wert |
| --- | --- |
| `verantwortlich` | `Julian` als Listeneintrag |
| `bereich` | `Backend` statt `Organisation` |
| `branch` | Dein tatsächlicher Codebranch, z. B. `backend/http` |
| `phase` | Passende Phase, z. B. `[[04 Entwicklungssetup]]` |
| `prioritaet` | Hoch, Mittel oder Niedrig |

`status` bleibt zunächst `Backlog`, `pull_request` leer. In der Eigenschaftenoberfläche Namen ohne Doppelpunkt eingeben.

Im Text Ziel und überprüfbare Punkte unter **Fertig, wenn** ergänzen. Auch die Textüberschrift an den Aufgabennamen anpassen.

## 4. Aufgabe bearbeiten

Karten per Ziehen verschieben:

**Backlog → Bereit → In Arbeit → Review → Erledigt**

- **Bereit:** Aufgabe ist klar beschrieben und dir zugewiesen.
- **In Arbeit:** Du hast begonnen; möglichst eine Aufgabe gleichzeitig.
- **Review:** Ergebnis veröffentlicht; bei Codeaufgaben PR-Link unter `pull_request` ergänzen.
- **Erledigt:** Kriterien erfüllt, von Kristian geprüft und nötiger Code nach `main` gemergt.

Obsidian speichert Änderungen automatisch auf deinem Rechner. Damit Kristian sie sieht, musst du sie über Git teilen.

## 5. Änderungen holen und teilen

**Vor dem Bearbeiten** im Organisationsordner im Terminal:

```powershell
git pull --ff-only
```

**Nach Änderungen** in Obsidian:

1. Git-Seitenleiste öffnen und die gewünschten Dateien über **Plus** stagen, also für den Commit auswählen.
2. **Strg + P → Git: Commit staged with specific message** ausführen; z. B. `docs: update Julian task progress` eingeben.
3. **Strg + P → Git: Push** ausführen.

**Commit speichert lokal, Push teilt über GitHub, Pull holt die Änderungen der anderen Person.** Automatische Git-Aktionen bleiben ausgeschaltet. Bei Konflikten gemeinsam klären.

Aufgabenänderungen im Organisationsordner teilen; Code separat im Backendordner committen und pushen. Den Organisationsbranch nicht in Codebranches mergen. Deine Obsidian-Fensteraufteilung bleibt lokal.
