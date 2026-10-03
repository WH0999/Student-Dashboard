# 🎓 Student Dashboard

Ein zentrales Dashboard für Studierende, das Stundenplan, Vorlesungslinks, Rückweg-Infos, Notizen und anstehende Aufgaben übersichtlich zusammenführt.

## 🚀 Features

- **Stundenplan**: Anzeige von Fach, Raum, Dozent und Uhrzeit
- **Vorlesungs-Links**: Schnellzugriff auf Moodle, GitHub und andere Ressourcen (individuell konfigurierbar)
- **Rückweg-Planung**: Geeignete Bahnverbindungen nach Vorlesungsende
- **Notizen**: Fachspezifisches Notizenfeld pro Veranstaltung
- **Aufgaben & Termine**: Übersicht über Klausuren, Abgaben und weitere Fristen

## 🎯 Ziel

Studierenden einen strukturierten, personalisierbaren Überblick über den Studienalltag bieten und den Zugriff auf relevante Informationen vereinfachen.

## 🛠️ Tech-Stack

- **Frontend**: [z. B. React, Vue, TypeScript]
- **Backend**: [z. B. Node.js, Express, Python Flask]
- **Datenbank**: [z. B. PostgreSQL, MongoDB, SQLite]
- **APIs**: [z. B. DB Navigator API für Bahnverbindungen, Moodle API]
- **Weitere Tools**: [z. B. Git, Docker, Vite]

> Hinweis: Tech-Stack nach euren tatsächlichen Entscheidungen anpassen.

## 📦 Installation

### Voraussetzungen

- Node.js (v18 oder höher)
- npm oder pnpm
- [Ggf. weitere Abhängigkeiten]

### Schritte

```bash
# Repository klonen
git clone [https://github.com/](https://github.com/)<euer-username>/student-dashboard.git

# In das Projektverzeichnis wechseln
cd student-dashboard

# Abhängigkeiten installieren
npm install

# Entwicklungsserver starten
npm run dev
```

## ⚙️ Konfiguration

1. `.env`-Datei im Root-Verzeichnis anlegen:
   ```env
   DATABASE_URL=deine_datenbank_url
   API_KEY=dein_api_key
   ```
2. Eigene API-Keys und Datenbankverbindungen eintragen.

## 📁 Projektstruktur

student-dashboard/
├── src/
│ ├── components/ # Wiederverwendbare UI-Komponenten
│ ├── pages/ # Seiten des Dashboards
│ ├── services/ # API-Calls und externe Services
│ ├── styles/ # Globale Styles
│ └── utils/ # Hilfsfunktionen
├── public/ # Statische Assets
├── .env # Umgebungsvariablen (nicht committen!)
├── package.json # Projektdependencies
└── README.md # Diese Datei

## 🗺️ Roadmap

- [ ] Grundgerüst des Dashboards erstellen
- [ ] Stundenplan-Modul implementieren
- [ ] Vorlesungs-Links integrieren
- [ ] Rückweg-Planung (Bahn-API) anbinden
- [ ] Notizen- und Aufgaben-Modul entwickeln
- [ ] Benutzerauthentifizierung hinzufügen
- [ ] UI/UX-Verbesserungen
- [ ] Testing und Bugfixes

## 👥 Team

- **Kristian Kleinschmidt** (2411594, TINF25CS1)
- **Julian Mennenöh**

## 📄 Lizenz

Dieses Projekt steht unter der [MIT-Lizenz](LICENSE).

---

© 2026 Student Dashboard – Ein Projekt von Kristian Kleinschmidt und Julian Mennenöh
