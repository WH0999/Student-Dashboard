import type { Lecture, ApiResult } from '../../shared/api'

export function isLecture(value: unknown): value is Lecture {
  if (typeof value !== 'object' || value === null) {
    return false
  }

  const lecture = value as Record<string, unknown>

  return (
    typeof lecture.startTime === 'string' &&
    typeof lecture.endTime === 'string' &&
    typeof lecture.name === 'string' &&
    ['lecturer', 'type', 'course'].every(
      (field) => lecture[field] === null || typeof lecture[field] === 'string'
    ) &&
    Array.isArray(lecture.rooms) &&
    lecture.rooms.every((room) => typeof room === 'string')
  )
}

export function isValidScheduleDate(value: unknown): value is string {
  if (typeof value !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(value)) {
    return false
  }

  const parsedDate = new Date(`${value}T00:00:00Z`)

  return !Number.isNaN(parsedDate.getTime()) && parsedDate.toISOString().slice(0, 10) === value
}

export async function getDaySchedule(
  profileId: number,
  date: string,
  request: typeof fetch = fetch
): Promise<ApiResult<Lecture[]>> {
  if (!Number.isSafeInteger(profileId) || profileId <= 0 || !isValidScheduleDate(date)) {
    return {
      ok: false,
      error: {
        code: 'invalid-request',
        message: 'Profil-ID oder Datum ist ungültig.'
      }
    }
  }

  const url = new URL(`http://127.0.0.1:8081/profiles/${profileId}/schedule/day`)
  url.searchParams.set('date', date)

  try {
    const response = await request(url.href, {
      headers: { Accept: 'application/json' },
      signal: AbortSignal.timeout(10_000),
      redirect: 'error'
    })

    if (!response.ok) {
      return {
        ok: false,
        error: {
          code: 'http',
          status: response.status,
          message: `Stundenplan konnte nicht geladen werden (HTTP ${response.status}).`
        }
      }
    }

    const invalidResponse: ApiResult<Lecture[]> = {
      ok: false,
      error: {
        code: 'invalid-response',
        message: 'Die Stundenplanantwort hat ein ungültiges Format.'
      }
    }

    const contentType = response.headers.get('content-type')?.split(';')[0].trim()
    if (contentType !== 'application/json') {
      return invalidResponse
    }

    const body = await response.text()
    let data: unknown

    try {
      data = JSON.parse(body)
    } catch {
      return invalidResponse
    }

    if (!Array.isArray(data) || !data.every(isLecture)) {
      return invalidResponse
    }

    return { ok: true, data }
  } catch (error) {
    const timedOut = error instanceof Error && ['TimeoutError', 'AbortError'].includes(error.name)

    return {
      ok: false,
      error: {
        code: timedOut ? 'timeout' : 'network',
        message: timedOut
          ? 'Das Laden des Stundenplans hat zu lange gedauert.'
          : 'Das Backend ist nicht erreichbar. Prüfe, ob es gestartet ist.'
      }
    }
  }
}
