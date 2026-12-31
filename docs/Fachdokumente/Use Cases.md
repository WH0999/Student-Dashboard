# Use-Case-Katalog

## Use-Cases inkl. Ausnahmen beschreiben

Alle Anwendungsfälle werden durch Studierende ausgelöst. Gemeinsame Vorbedingungen sind eine gestartete Desktop-Anwendung und ein ausgewähltes lokales Profil. Fachbezogene Abläufe benötigen ein zugehöriges Fach; aktuelle externe Daten eine Internetverbindung und einen erreichbaren Anbieter. Die folgende Übersicht wird durch die konkreten Abläufe darunter präzisiert.

| Anwendungsfall | Normaler Ablauf | Alternative / Ausnahme |
| --- | --- | --- |
| Tagesplan prüfen | Tag auswählen und Veranstaltungen ansehen. | Bei einem freien Tag einen Hinweis anzeigen; bei API-Ausfall die fehlende Aktualisierung melden. |
| Ressourcen öffnen | Fach auswählen und hinterlegten Link öffnen. | Fehlt ein Link, kann er ergänzt werden; ungültige URLs werden beim Speichern abgewiesen. |
| Notizen bearbeiten | Fach auswählen, Notiz ändern und speichern. | Bei einem Speicherfehler bleibt der Text zur erneuten Speicherung erhalten. |
| Aufgabe verwalten | Titel und Fälligkeit erfassen, optional ein Fach zuordnen und später als erledigt markieren. | Leere Titel werden abgewiesen; Aufgaben ohne Fachzuordnung sind möglich; überfällige Aufgaben bleiben sichtbar. |
| Heimfahrt planen | Ziel festlegen und Verbindungen nach Vorlesungsende abrufen. | Ohne Veranstaltung eine eigene Abfahrtszeit wählen; bei fehlenden Verbindungen oder API-Ausfall einen Hinweis anzeigen. |

### UC1 – Tagesplan prüfen (F1)

**Ziel:** Veranstaltungen des gewählten Tages sehen und die aktuell laufende Veranstaltung unabhängig davon erkennen.

**Hauptablauf:** Tag auswählen → Stundenplan für den Profilkurs laden → Fach, Räume, Dozent und Zeiten anzeigen → aktuelle Veranstaltung aus dem heutigen Plan bestimmen und Restzeit fortlaufend aktualisieren.

**Alternativen und Ausnahmen:** Ein freier Tag zeigt einen Leerhinweis; fehlende Räume/Dozenten werden als fehlende Angaben dargestellt. Läuft derzeit keine Veranstaltung, zeigt die Statusanzeige dies unabhängig vom gewählten Tag. Bei Anbieterfehler bleibt der Fehler sichtbar und darf nicht als freier Tag erscheinen. Ohne aktuelle Daten kann die Restzeit nicht zuverlässig ermittelt werden. Ein optionaler Cache muss Alter und fehlende Aktualität erkennbar machen.

**Ergebnis:** Der angezeigte Tag ist eindeutig, aktuelle Statusinformationen beruhen auf dem heutigen Plan. Umgang mit zeitlich überlappenden Veranstaltungen und Auswahl ihrer Statusanzeige ist noch abzustimmen.

### UC2 – Ressourcen verwalten und öffnen (F2)

**Ziel:** Einen Link beim passenden Fach wiederfinden und sicher öffnen.

**Hauptablauf:** Fach auswählen → Linktitel und HTTP-/HTTPS-URL erfassen → Eingaben prüfen und speichern → gespeicherten Link anzeigen → im externen Browser öffnen. Bearbeiten ersetzt Titel und URL; Löschen entfernt den gewählten Link.

**Alternativen und Ausnahmen:** Ohne Links kann ein erster Link angelegt werden. Leere Titel, unzulässige oder ungültige URLs werden mit Hinweis abgewiesen. Bei Speicherfehler bleiben Eingaben erhalten; nach einem Profil-/Kurswechsel werden veraltete Fachzuordnungen nicht stillschweigend wiederverwendet. Die aktuelle Backend-Präfixprüfung erfüllt die vollständige URL-Anforderung noch nicht.

**Ergebnis:** Erfolgreich gespeicherte Änderungen bleiben nach Neustart beim richtigen Profil/Fach erhalten; fremde Schemas werden nicht geöffnet.

### UC3 – Notizen bearbeiten (F3)

**Ziel:** Persönliche fachbezogene Inhalte dauerhaft ablegen.

**Hauptablauf:** Fach auswählen → vorhandene Notiz oder leeren Editor öffnen → Text bearbeiten → speichern → erfolgreichen Speicherzustand anzeigen → nach erneutem Öffnen denselben Inhalt laden. Pro Profil/Fach gibt es eine Notiz.

**Alternativen und Ausnahmen:** Bei Speicherfehler bleibt der Text erhalten und kann erneut gespeichert werden. Ein leeres Dokument ist zulässig und nicht automatisch gelöscht. Vor Profil-/Fachwechsel dürfen ungespeicherte Änderungen nicht unbemerkt verloren gehen; genaue Speicherauslösung und Wechselrückfrage sind noch als UX-Entscheidung festzulegen. Größenüberschreitung wird verständlich gemeldet. Markdown wird ohne ausführbare Inhalte dargestellt.

**Ergebnis:** Bestätigte Inhalte sind dauerhaft dem Profil/Fach zugeordnet; fehlgeschlagene Speicherung wird nicht als erfolgreich angezeigt.

### UC4 – Aufgabe oder Termin verwalten (F4)

**Ziel:** Fällige und überfällige Arbeit mit optionalem Fachbezug im Blick behalten.

**Hauptablauf:** Titel und Fälligkeit erfassen → optional Fach wählen → speichern → Aufgabe anzeigen → Angaben bearbeiten, erledigen oder löschen. Eine Fachzuordnung kann später ergänzt, geändert oder entfernt werden.

**Alternativen und Ausnahmen:** Leere Titel und ungültige Fälligkeiten werden abgewiesen. Ohne Fach bleibt die Aufgabe gültig; eine gültige vergangene Fälligkeit wird als überfällig angezeigt. Bei Speicherfehler bleiben Eingaben bestehen. Die technische Behandlung beim späteren Löschen eines referenzierten Fachs ist vor dem Datenmodell festzulegen; es dürfen keine ungültigen Verweise entstehen.

**Ergebnis:** Titel, Fälligkeit, optionale Fachzuordnung und Erledigungsstatus bleiben nach Neustart erhalten. Klausur/Abgabe können im Titel bezeichnet werden; ein eigenes Pflichtfeld für Terminarten wird damit nicht neu eingeführt.

### UC5 – Heimfahrt planen (F5)

**Ziel:** Passende Rückverbindungen ab einer geeigneten Abfahrtszeit finden.

**Hauptablauf:** Start und Ziel festlegen → gewünschtes Vorlesungsende als früheste Abfahrt übernehmen → Verbindungen beim Anbieter abfragen → Abfahrts-/Ankunftszeiten und Umstiege anzeigen.

**Alternativen und Ausnahmen:** An vorlesungsfreien Tagen oder bei eigener Planung Abfahrtszeit manuell wählen. Unvollständige Haltestellenangaben vor der Abfrage erläutern. „Keine Verbindung gefunden“ von Anbieterfehler und fehlender Internetverbindung unterscheiden; lokale Funktionen bleiben erreichbar. Wegzeit von der Hochschule zur Haltestelle, Berücksichtigung von Verspätungen und Aktualisierungsintervall sind mit dem konkreten Anbieter noch festzulegen.

**Ergebnis:** Ergebnisse starten frühestens zur gewählten Zeit und beziehen sich erkennbar auf Start/Ziel. Es erfolgt keine Fahrkartenbuchung.
