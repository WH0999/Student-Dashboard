---
projekt: Student Dashboard
typ: Konzept
phase: Entwicklungssetup
status: Entwurf
verantwortlich: []
erstellt: 2026-10-23
tags:
  - projektverwaltung
  - kanban
---

# Kanban mit Obsidian Bases

## Grundidee

Eine konkrete Aufgabe entspricht einer Markdown-Notiz unter `Aufgaben/` im Vault. Die Phasennotizen bleiben unsere Gliederung; jede Aufgabe verweist über `phase` auf die passende Phase. Checklisten innerhalb einer Notiz sind Unteraufgaben und keine eigenen Karten.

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

Die Phasennotizen verwenden zusätzlich `reihenfolge` als Zahl. Ihr `status` beschreibt den Planungsstand; nur Notizen mit `typ: Aufgabe` erscheinen auf dem Aufgabenboard.

## Board und Ansichten

Vorschlag: `Aufgaben.base` im Hauptordner des Vaults mit Filtern auf den Ordner `Aufgaben/`, `projekt == "Student Dashboard"` und `typ == "Aufgabe"`.

- **Kanban:** Nach der Texteigenschaft `status` gruppieren; Spalten manuell als **Backlog → Bereit → In Arbeit → Review → Erledigt** anordnen.
- **Tabelle:** Dieselben Aufgaben mit Phase, Status, Verantwortlichen, Priorität und Fälligkeit anzeigen.

Bases ist bereits aktiviert. Die native Kanban-Ansicht setzt **Obsidian 1.14 oder neuer** voraus. Beim Verschieben einer Karte wird die Status-Eigenschaft ihrer Notiz aktualisiert. In älteren Versionen können wir zunächst die Tabellenansicht nutzen und den Status dort bearbeiten.

## Gemeinsame Nutzung

1. Neue Aufgabe unter `Aufgaben/` aus einer gemeinsamen Vorlage anlegen, `typ: Aufgabe`, Projekt und `status: Backlog` setzen; Phase verlinken.
2. Ziel und ein kurzes Kriterium „Fertig, wenn …“ festhalten. Beim Einplanen Verantwortliche und Priorität ergänzen, dann auf **Bereit** setzen.
3. Pro Person möglichst nur eine Aufgabe gleichzeitig **In Arbeit** halten; Blockaden in der Aufgabennotiz festhalten.
4. Über **Review** gemeinsam prüfen und anschließend auf **Erledigt** setzen.
5. Vor dem Bearbeiten den Branch aktualisieren und Änderungen anschließend über Git teilen. Den Status nur in der Aufgabennotiz pflegen; die Base zeigt denselben Stand automatisch.

Die Vorlage liegt unter `Vorlagen/Aufgabe.md` und enthält bereits `typ: Aufgabe`, das Projekt und den Anfangsstatus. Sie erscheint wegen des Ordnerfilters nicht auf dem Board. Neue Karten zunächst über diese Vorlage unter `Aufgaben/` anlegen; die weiteren Eigenschaften werden durch den Plus-Knopf einer Kanban-Spalte nicht automatisch vollständig gesetzt.

## Nächster Schritt

Nach gemeinsamer Abstimmung die Aufgaben-Vorlage und `Aufgaben.base` anlegen. Dieses Dokument ist zunächst das Konzept; es wurden noch keine Aufgaben oder Board-Dateien erzeugt.

## Quellen

- [Obsidian: Kanban-Ansicht und Verschieben von Karten](https://obsidian.md/help/bases/views/kanban)
- [Obsidian: Bases und Speicherung in Markdown-Eigenschaften](https://obsidian.md/help/bases)
