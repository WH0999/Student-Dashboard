export interface Profile {
  id: number
  name: string
  dhbw: string
  course: string
  home_station_id: string
}

export interface DashboardApi {
  getProfiles(): Promise<Profile[]>
}

export type ApiResult<T> =
  | { ok: true; data: T }
  | {
      ok: false
      error: {
        code: 'network' | 'timeout' | 'http' | 'invalid-response' | 'forbidden'
        message: string
        status?: number
      }
    }

export const API_CHANNELS = {
  getProfiles: 'dashboard:profiles:list'
} as const
