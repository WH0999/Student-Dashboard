---
projekt: Student Dashboard
typ: Konzept
phase: Entwicklungssetup
status: Anpassung notwendig
verantwortlich:
  - Kristian
erstellt: 2026-10-23
tags:
  - projektverwaltung
  - kanban
---

# Kanban mit Obsidian Bases

## Grundidee

Eine konkrete Aufgabe entspricht einer Markdown-Notiz unter `tasks/` im Vault. Die Phasennotizen bleiben unsere Gliederung; jede Aufgabe verweist über `phase` auf die passende Phase. Checklisten innerhalb einer Notiz sind Unteraufgaben und keine eigenen Karten.

Die parallele Arbeit mit Entwicklungsbranches, Worktrees und Reviews ist in [[Zusammenarbeit mit Git und Obsidian - Konzept]] festgelegt. Die konkreten Einrichtungsschritte stehen in [[Zusammenarbeit mit Git und Obsidian - Anleitung]].

## Eigenschaften einer Aufgabe

| Eigenschaft | Obsidian-Typ | Verwendung |
| --- | --- | --- |
| `projekt` | Text | `Student Dashboard` |
| `typ` | Text | `Aufgabe`; kennzeichnet Karten für die Base |
| `phase` | Text mit internem Link | Zum Beispiel `"[[01 Projektstart]]"` |
| `status` | Text | Backlog, Bereit, In Arbeit, Review oder Erledigt |
| `verantwortlich` | Liste | Zuständige Person; zunächst leer |
| `prioritaet` | Text | Hoch, Mittel oder Niedrig |
| `faellig` | Datum | Optional; nur bei einem vereinbarten Termin |
| `erstellt` | Datum | Datum beim Anlegen |

Für die bereichsübergreifende Zusammenarbeit werden zusätzlich `bereich`, `branch` und `pull_request` eingeführt. Die genaue Bedeutung, erlaubten Werte und persönlichen Ansichten legt das verlinkte Arbeitskonzept fest; die einmalige Umstellung der bestehenden Vorlage und Base steht in der Anleitung.

Die Phasennotizen verwenden zusätzlich `reihenfolge` als Zahl. Ihr `status` beschreibt den Planungsstand; nur Notizen mit `typ: Aufgabe` erscheinen auf dem Aufgabenboard.

## Board und Ansichten

`Todos.base` liegt bereits im Hauptordner des Vaults und filtert auf den Ordner `tasks/`, `projekt == "Student Dashboard"` und `typ == "Aufgabe"`.

- **Kanban:** Nach der Texteigenschaft `status` gruppieren; Spalten manuell als **Backlog → Bereit → In Arbeit → Review → Erledigt** anordnen.
- **Tabelle:** Dieselben Aufgaben mit Phase, Status, Verantwortlichen, Priorität und Fälligkeit anzeigen.

Bases ist bereits aktiviert. Die native Kanban-Ansicht setzt **Obsidian 1.14 oder neuer** voraus. Beim Verschieben einer Karte wird die Status-Eigenschaft ihrer Notiz aktualisiert. In älteren Versionen können wir zunächst die Tabellenansicht nutzen und den Status dort bearbeiten.

## Gemeinsame Nutzung

1. Neue Aufgabe unter `tasks/` aus der Vorlage `templates/Task.md` anlegen, `typ: Aufgabe`, Projekt und `status: Backlog` setzen; Phase verlinken.
2. Ziel und ein kurzes Kriterium „Fertig, wenn …“ festhalten. Beim Einplanen Verantwortliche und Priorität ergänzen, dann auf **Bereit** setzen.
3. Pro Person möglichst nur eine Aufgabe gleichzeitig **In Arbeit** halten; Blockaden in der Aufgabennotiz festhalten.
4. Über **Review** gemeinsam prüfen und anschließend auf **Erledigt** setzen.
5. Vor dem Bearbeiten den Organisationsworktree aktualisieren und Änderungen anschließend über Git teilen. Den Status nur in der Aufgabennotiz pflegen; die Base zeigt denselben lokal gespeicherten Stand automatisch. Änderungen der anderen Person werden erst nach deren Push und dem eigenen Pull sichtbar.

Die Vorlage liegt unter `templates/Task.md` und enthält bereits `typ: Aufgabe`, das Projekt und den Anfangsstatus. Sie erscheint wegen des Ordnerfilters nicht auf dem Board. Neue Karten zunächst über diese Vorlage unter `tasks/` anlegen; die weiteren Eigenschaften werden durch den Plus-Knopf einer Kanban-Spalte nicht automatisch vollständig gesetzt.

## Nächster Schritt

Vorlage, `Todos.base` und eine erste Aufgabe sind vorhanden. Als Nächstes werden Bereichs- und Personenansichten sowie die zusätzlichen Aufgabeneigenschaften nach [[Zusammenarbeit mit Git und Obsidian - Anleitung#5. Einmalig Aufgaben und Board vorbereiten]] eingerichtet.

## Quellen

- [Obsidian: Kanban-Ansicht und Verschieben von Karten](https://obsidian.md/help/bases/views/kanban)
- [Obsidian: Bases und Speicherung in Markdown-Eigenschaften](https://obsidian.md/help/bases)
