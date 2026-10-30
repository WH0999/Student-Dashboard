import type { ApiResult, Profile } from '../../shared/api'

const PROFILES_URL = 'http://127.0.0.1:8081/profiles'
const REQUEST_TIMEOUT_MS = 10_000

function isProfile(value: unknown): value is Profile {
  if (typeof value !== 'object' || value === null) return false

  const profile = value as Record<string, unknown>
  return (
    typeof profile.id === 'number' &&
    Number.isSafeInteger(profile.id) &&
    profile.id > 0 &&
    ['name', 'dhbw', 'course', 'home_station_id'].every(
      (field) => typeof profile[field] === 'string'
    )
  )
}

export async function getProfiles(request: typeof fetch = fetch): Promise<ApiResult<Profile[]>> {
  try {
    const response = await request(PROFILES_URL, {
      headers: { Accept: 'application/json' },
      signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
      redirect: 'error'
    })

    if (!response.ok) {
      return {
        ok: false,
        error: {
          code: 'http',
          status: response.status,
          message: `Profile konnten nicht geladen werden (HTTP ${response.status}).`
        }
      }
    }

    const contentType = response.headers.get('content-type')?.split(';')[0].trim()
    if (contentType !== 'application/json') {
      return {
        ok: false,
        error: { code: 'invalid-response', message: 'Die Profilantwort hat ein ungültiges Format.' }
      }
    }

    let data: unknown
    try {
      data = await response.json()
    } catch (error) {
      if (error instanceof Error && ['TimeoutError', 'AbortError'].includes(error.name)) throw error
      return {
        ok: false,
        error: {
          code: 'invalid-response',
          message: 'Die Profilantwort enthält kein gültiges JSON.'
        }
      }
    }

    if (!Array.isArray(data) || !data.every(isProfile)) {
      return {
        ok: false,
        error: { code: 'invalid-response', message: 'Die empfangenen Profildaten sind ungültig.' }
      }
    }

    return { ok: true, data }
  } catch (error) {
    const timedOut = error instanceof Error && ['TimeoutError', 'AbortError'].includes(error.name)
    return {
      ok: false,
      error: {
        code: timedOut ? 'timeout' : 'network',
        message: timedOut
          ? 'Das Laden der Profile hat zu lange gedauert. Versuche es erneut.'
          : 'Das Backend ist nicht erreichbar. Prüfe, ob es gestartet ist.'
      }
    }
  }
}
