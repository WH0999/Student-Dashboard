import { useEffect, useState, type JSX } from 'react'
import type { Lecture } from '../../../../../shared/api'
import { getScheduleDate } from '../../../utils/scheduleDate'
import '../../../assets/TimetableCard.css'

const timeFormatter = new Intl.DateTimeFormat('de-DE', {
  hour: '2-digit',
  minute: '2-digit',
  timeZone: 'Europe/Berlin'
})

function formatTime(timestamp: string): string {
  const date = new Date(timestamp)

  if (Number.isNaN(date.getTime())) {
    return 'unbekannt'
  }

  return timeFormatter.format(date)
}

interface TimetableCardProps {
  profileId: number | null
}

type ScheduleState =
  | { status: 'loading' }
  | { status: 'success'; requestKey: string; lectures: Lecture[] }
  | { status: 'error'; requestKey: string; message: string }

export function TimetableCard({ profileId }: TimetableCardProps): JSX.Element {
  const [state, setState] = useState<ScheduleState>({
    status: 'loading'
  })

  const [now, setNow] = useState(() => Date.now())
  const [attempt, setAttempt] = useState(0)
  const date = getScheduleDate(now)
  const requestKey = `${profileId}:${date}:${attempt}`
  const currentState: ScheduleState =
    state.status !== 'loading' && state.requestKey !== requestKey ? { status: 'loading' } : state

  useEffect(() => {
    if (profileId === null) return

    const refreshClock = (): void => {
      setNow(Date.now())
    }

    const timer = window.setInterval(refreshClock, 1000)
    window.addEventListener('focus', refreshClock)
    document.addEventListener('visibilitychange', refreshClock)

    return () => {
      window.clearInterval(timer)
      window.removeEventListener('focus', refreshClock)
      document.removeEventListener('visibilitychange', refreshClock)
    }
  }, [profileId])

  useEffect(() => {
    if (profileId === null) return

    let active = true

    void window.api
      .getDaySchedule(profileId, date)
      .then((lectures) => {
        if (active) {
          setState({ status: 'success', requestKey, lectures })
        }
      })
      .catch((error: unknown) => {
        if (active) {
          setState({
            status: 'error',
            requestKey,
            message:
              error instanceof Error ? error.message : 'Stundenplan konnte nicht geladen werden.'
          })
        }
      })

    return () => {
      active = false
    }
  }, [profileId, date, requestKey])

  function reloadSchedule(): void {
    if (profileId === null) return

    setState({ status: 'loading' })
    setAttempt((previous) => previous + 1)
  }

  return (
    <div className="dashboard-timetable dashboard-card">
      <div className="dashboard-timetable__header">
        <h2>Stundenplan</h2>

        <button
          className="dashboard-timetable__reload"
          type="button"
          onClick={reloadSchedule}
          disabled={profileId === null || currentState.status === 'loading'}
        >
          Aktualisieren
        </button>
      </div>

      {profileId === null && <p>Wähle ein Profil aus, um deinen Stundenplan anzuzeigen.</p>}

      {profileId !== null && currentState.status === 'loading' && (
        <p role="status">Stundenplan wird geladen …</p>
      )}

      {profileId !== null && currentState.status === 'error' && (
        <p role="alert">{currentState.message}</p>
      )}

      {profileId !== null &&
        currentState.status === 'success' &&
        (currentState.lectures.length === 0 ? (
          <p>Heute sind keine Vorlesungen eingetragen.</p>
        ) : (
          <ul className="dashboard-timetable__list">
            {currentState.lectures.map((lecture, index) => {
              const rooms = lecture.rooms
                .map((room) => room.trim())
                .filter((room) => room.length > 0)

              const lecturer = lecture.lecturer?.trim()
              const startTime = Date.parse(lecture.startTime)
              const endTime = Date.parse(lecture.endTime)
              const isActive = startTime <= now && now < endTime

              return (
                <li
                  className={
                    isActive
                      ? 'dashboard-timetable__lecture dashboard-timetable__lecture--active'
                      : 'dashboard-timetable__lecture'
                  }
                  key={`${lecture.startTime}-${lecture.name}-${index}`}
                >
                  <p className="dashboard-timetable__time">
                    <time dateTime={lecture.startTime}>{formatTime(lecture.startTime)}</time>
                    {' - '}
                    <time dateTime={lecture.endTime}>{formatTime(lecture.endTime)}</time>
                  </p>

                  <div className="dashboard-timetable__details">
                    {isActive && <span className="dashboard-timetable__badge">Jetzt</span>}
                    <h3 className="dashboard-timetable__subject">
                      {lecture.name.trim() || 'Veranstaltung ohne Titel'}
                    </h3>

                    <p className="dashboard-timetable__rooms">
                      {rooms.length > 0
                        ? `${rooms.length === 1 ? 'Raum' : 'Räume'} ${rooms.join(', ')}`
                        : 'Raum nicht angegeben'}
                    </p>

                    {lecturer && <p className="dashboard-timetable__lecturer">{lecturer}</p>}
                  </div>
                </li>
              )
            })}
          </ul>
        ))}
    </div>
  )
}
