export interface Profile {
  id: number
  name: string
  dhbw: string
  course: string
  home_station_id: string
}

export interface Lecture {
  startTime: string
  endTime: string
  name: string
  lecturer: string | null
  rooms: string[]
  type: string | null
  course: string | null
}

export interface DashboardApi {
  getProfiles(): Promise<Profile[]>
  getDaySchedule(profileId: number, date: string): Promise<Lecture[]>
}

export type ApiResult<T> =
  | { ok: true; data: T }
  | {
      ok: false
      error: {
        code: 'network' | 'timeout' | 'http' | 'invalid-response' | 'invalid-request' | 'forbidden'
        message: string
        status?: number
      }
    }

export const API_CHANNELS = {
  getProfiles: 'dashboard:profiles:list',
  getDaySchedule: 'dashboard:schedule:day'
} as const
