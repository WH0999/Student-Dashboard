import { ElectronAPI } from '@electron-toolkit/preload'
import type { DashboardApi } from '../shared/api'

declare global {
  interface Window {
    electron: ElectronAPI
    api: DashboardApi
  }
}
