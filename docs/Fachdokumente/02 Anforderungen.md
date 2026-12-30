# Anforderungskatalog

## Funktionale Anforderungen

- **F1 – Stundenplan:** Veranstaltungen mit Fach, Raum, Dozent und Uhrzeit für den ausgewählten Tag anzeigen. Eine Statusanzeige zeigt die aktuell laufende Veranstaltung und die verbleibende Zeit.
- **F2 – Vorlesungs-Links:** Eigene Links zu Moodle, GitHub und weiteren Ressourcen pro Fach speichern, bearbeiten und öffnen.
- **F3 – Notizen:** Fachbezogene Notizen erstellen, bearbeiten und lokal speichern.
- **F4 – Aufgaben & Termine:** Aufgaben, Klausuren und Abgaben mit Fälligkeitsdatum verwalten; Aufgaben optional einem Fach zuordnen und als erledigt markieren.
- **F5 – Rückweg-Planung:** Nach Vorlesungsende passende Bahnverbindungen zu einem selbst festgelegten Ziel anzeigen.
- **F6 – Wetter (Could):** Aktuelles Wetter für einen festgelegten Ort kompakt neben dem Datum anzeigen.

## Nicht-Funktionale Anforderungen

- **NF1 - Bedienbarkeit:** Eine übersichtliche Oberfläche mit verständlichen Beschriftungen und per Tastatur erreichbaren Bedienelementen.
- **NF2 - Zuverlässigkeit:** API-Ausfälle verständlich anzeigen; lokal gespeicherte Notizen und Aufgaben bleiben nutzbar.
- **NF3 - Datenschutz:** Persönliche Einträge lokal speichern. Externe Dienste erhalten nur die für die jeweilige Abfrage benötigten Daten.
- **NF4 - Performance:** Lokal gespeicherte Inhalte sollen nach dem Öffnen der Ansicht innerhalb von zwei Sekunden erscheinen. Externe Abfragen zeigen einen Ladezustand.
- **NF5 - Wartbarkeit:** Oberfläche, Datenhaltung und API-Anbindungen getrennt aufbauen, damit Änderungen überschaubar bleiben.

Diese Punkte sind Abnahmeanforderungen, keine bereits gemessenen Ergebnisse. Die Zwei-Sekunden-Vorgabe gilt für lokal gespeicherte Inhalte; Testsystem, Datenmenge, Messbeginn beim Öffnen der Ansicht und Ergebnis werden bei der Prüfung protokolliert. Eine belastbare Messumgebung ist noch festzulegen. Externe Antwortzeiten werden getrennt bewertet und dürfen nicht das lokale Bearbeiten blockieren.

## Anforderungen priorisieren (Must/Should/Could)

- **Must:** Die fünf Kernfunktionen F1–F5 sowie lokale Speicherung und verständliche Fehlerbehandlung.
- **Should:** Zuletzt geladene Stundenplandaten bei API-Ausfällen mit Aktualisierungszeit anzeigen; Aufgaben nach Fälligkeit sortieren.
- **Could:** Wetteranzeige neben dem Datum (F6), Erinnerungen und Export von Notizen oder Aufgaben. Diese Erweiterungen gehören zunächst nicht zum Mindestumfang.

Die fachlichen Must/Should/Could-Stufen sind von `prioritaet: Hoch/Mittel/Niedrig` einzelner Kanban-Aufgaben zu unterscheiden. Eine technische Vorarbeit kann hoch priorisiert sein, ohne eine zusätzliche Produktfunktion zu begründen.

## Akzeptanzkriterien festlegen

- **F1:** Für einen ausgewählten Tag werden die gelieferten Veranstaltungen mit Fach, Raum, Dozent und Uhrzeit angezeigt; fehlende Angaben und freie Tage sind erkennbar. Die Statusanzeige zeigt unabhängig vom ausgewählten Tag die aktuell laufende Veranstaltung und aktualisiert die Restzeit automatisch. Läuft keine Veranstaltung, wird dies angezeigt; bei fehlenden aktuellen Stundenplandaten wird die fehlende Datenbasis kenntlich gemacht.
- **F2:** Ein Link lässt sich einem Fach zuordnen, bearbeiten und im Browser öffnen. Er bleibt nach einem Neustart erhalten.
- **F3:** Eine gespeicherte Notiz erscheint nach einem Neustart unverändert beim zugehörigen Fach.
- **F4:** Aufgaben lassen sich anlegen, bearbeiten, löschen und erledigen. Eine Fachzuordnung lässt sich hinzufügen, ändern und entfernen und ist in der Aufgabenübersicht sichtbar. Fälligkeit, Fachzuordnung und Erledigungsstatus bleiben nach einem Neustart erhalten.
- **F5:** Bei verfügbarem API-Angebot werden Verbindungen zum gewählten Ziel frühestens ab Vorlesungsende bzw. der eigenen Abfahrtszeit angezeigt.
- **F6 (bei Umsetzung):** Neben dem Datum erscheinen für den festgelegten Ort Temperatur und Wetterzustand. Bei fehlenden Wetterdaten wird die Nichtverfügbarkeit angezeigt; die übrigen Dashboard-Funktionen bleiben nutzbar.
- **Fehlerfälle:** Ein API-Ausfall erzeugt eine verständliche Meldung; lokal gespeicherte Notizen und Aufgaben lassen sich weiterhin öffnen und bearbeiten.

### Ergänzende Abnahmefälle

| Bezug | Konkrete Prüfung und erwartetes Ergebnis |
| --- | --- |
| Profilvoraussetzung | Profil anlegen/ändern, Anwendung neu starten und Profil wieder auswählen; Kurs und Heimathaltestellen-ID bleiben erhalten. Ein Profilwechsel vermischt keine lokalen Einträge |
| F1 | Freien Tag, fehlende optionale Angaben, ungültiges Datum sowie Tages-/Zeitzonenwechsel prüfen; für die Statusanzeige heutigen Plan und Uhrzeit verwenden. Überlappungsregel vor endgültiger Abnahme festlegen |
| F2 | Anlegen, Ändern und Löschen mit Neustart prüfen; nach Löschen bleibt der Link entfernt. Ungültige URLs und nicht erlaubte Schemas werden weder gespeichert noch geöffnet; Fehler erhalten die Eingabe |
| F3 | Leere und mehrzeilige Notiz sowie Unicode speichern/erneut öffnen; Löschen getrennt vom leeren Inhalt prüfen. Speicherfehler, Profilwechsel und Größenlimit verursachen keinen unbemerkten Textverlust |
| F4 | Ohne Fach anlegen, Fach ergänzen/ändern/entfernen, Fälligkeit bearbeiten, erledigen und löschen; Neustart bestätigt jede erfolgreiche Änderung. Leere Titel/ungültige Daten werden abgewiesen, überfällige Einträge bleiben erkennbar |
| F5 | Vorlesungsende und eigene Abfahrtszeit mit kontrollierten Anbieterdaten prüfen; keine frühere Verbindung anzeigen. Leere Ergebnisse und Fehler unterscheiden; Zusatzregeln vor Abnahme abstimmen |
| Offline | Bei nicht erreichbarem Rapla-/Bahndienst bereits lokale Einträge öffnen, ändern und speichern; fehlende aktuelle externe Daten verständlich kennzeichnen. Dieser vollständige Ablauf ist noch nicht nachgewiesen |
| Bedienbarkeit / Performance | Kernfunktionen per Tastatur, bei 200 % Vergrößerung und in beiden Farbmodi prüfen; Kontraste messen, Screenreader-Durchlauf sowie lokale Ladezeit mit dokumentiertem Testaufbau protokollieren |
