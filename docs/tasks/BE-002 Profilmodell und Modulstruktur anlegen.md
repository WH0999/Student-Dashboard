---
projekt: Student Dashboard
typ: Aufgabe
phase: "[[04 Entwicklungssetup]]"
status: Erledigt
verantwortlich:
  - Julian
prioritaet: Mittel
faellig:
erstellt: 2026-10-25
bereich: Backend
branch: backend/profiles
pull_request:
tags:
  - aufgabe
  - nachtraeglich-erfasst
---

# BE-002 Profilmodell und Modulstruktur anlegen

## Beschreibung

Die bereits vorhandene Profilstruktur und ihre Aufnahme in backend/main rückblickend als ein Arbeitspaket erfassen. Der Umfang ist das Rust-Datenmodell, noch keine persistente Profilverwaltung oder Profil-API.

## Umgesetzt

- [x] Die Struktur Profile enthält die privaten String-Felder name, dhbw, course und train.
- [x] Profile::new übernimmt die vier Angaben und erzeugt eigene Strings.
- [x] Getter für Name, Kurs, DHBW und Haltestelle sind vorhanden.
- [x] Das Profil ist über profile/mod.rs und pub mod profile im Programmeinstieg eingebunden.
- [x] Das Profilmodell ist sowohl in backend/profiles als auch in backend/main und backend/http vorhanden.

## Noch offen bis Erledigt

- [ ] Konstruktor und Getter sind geprüft und relevante Testergebnisse dokumentiert.
- [ ] Ein PR für die Integration nach main ist verlinkt und durch Kristian geprüft.
- [ ] Das Profilmodell ist nach main integriert.

## Nachweis

- [e40a628 – Profilstruktur auf backend/profiles, 24.10.2026](https://github.com/WH0999/Student-Dashboard/commit/e40a628c619e9995eba680557e66bdd1bd7c9631)
- [22e1f14 – Profilmodul auf backend/main, 24.10.2026](https://github.com/WH0999/Student-Dashboard/commit/22e1f147f848650a0cd07c4a869cb922ba14be8f)

## Prüfstand

Nachträglich am 25.10.2026 anhand der GitHub-Commits und Branch-Dateibäume erfasst. Verantwortlich ist Julian; die Commitautoren sind Julian bzw. KleinBuli.

Status Review bedeutet bei diesen rückblickend angelegten Aufgaben: Die veröffentlichte Umsetzung ist vorhanden und soll nachgeprüft werden. Historische Tests oder Freigaben werden damit nicht bestätigt. Die PR-Liste des Repositorys war bei der Erfassung leer; deshalb bleibt pull_request leer.

Die beiden Profil-Commits gehören zu demselben fachlichen Arbeitspaket; sie werden nicht als doppelte Leistung gezählt. Die Commithistorie belegt keinen Merge zwischen backend/profiles und backend/main, wohl aber das Vorhandensein des Modells in beiden Ständen. Validierung, Datenbankanbindung und HTTP-Endpunkte sind durch diese Aufgabe nicht als umgesetzt behauptet. Es wurden bei der Erfassung keine Rust-Tests ausgeführt.
