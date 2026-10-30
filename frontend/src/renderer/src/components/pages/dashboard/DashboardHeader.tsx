import type { JSX } from 'react'
import '../../../assets/DashboardHeader.css'

export function DashboardHeader(): JSX.Element {
  // Demo values
  const day = 'Montag'
  const date = '26. Oktober'
  const weather = '14 °C · Heiter'

  return (
    <header className="dashboard-header">
      <h1 className="dashboard-header__title">Student Dashboard</h1>

      <div className="dashboard-header__controls">
        <p className="dashboard-header__date">
          {day}, {date}
        </p>

        <p className="dashboard-header__weather">
          <span aria-hidden="true">🌤️</span> {weather}
        </p>

        <button
          className="dashboard-header__theme-button"
          type="button"
          aria-label="Darstellungsmodus wechseln"
        >
          <span aria-hidden="true">☀️ / 🌙</span>
        </button>

        <button
          className="dashboard-header__settings-button"
          type="button"
          aria-label="Einstellungen öffnen"
        >
          <span aria-hidden="true">⚙️</span>
        </button>
      </div>
    </header>
  )
}
