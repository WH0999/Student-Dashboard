import type { JSX } from 'react'
import '../assets/LectureStatus.css'

export function LectureStatus(): JSX.Element {
  // Demo values
  const subject = 'Softwareengineering'
  const startTime = '08:00'
  const endTime = '09:30'
  const durationMinutes = 90
  const remainingMinutes = 35
  const elapsedMinutes = durationMinutes - remainingMinutes

  return (
    <section className="lecture-status" aria-label="Aktuelle Vorlesung">
      <p className="lecture-status__subject">
        <span className="lecture-status__dot" aria-hidden="true" />
        <span>Jetzt: {subject}</span>
      </p>
      <p className="lecture-status__time">
        {startTime} - {endTime}
      </p>
      <progress
        className="lecture-status__progress"
        value={elapsedMinutes}
        max={durationMinutes}
        aria-label="Vorlesungsfortschritt"
        aria-valuetext={`${elapsedMinutes} von ${durationMinutes} Minuten vergangen`}
      />
      <p className="lecture-status__remaining">Noch {remainingMinutes} Min.</p>
    </section>
  )
}
