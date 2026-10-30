import { contextBridge, ipcRenderer } from 'electron'
import { electronAPI } from '@electron-toolkit/preload'
import {
  API_CHANNELS,
  type ApiResult,
  type DashboardApi,
  type Profile,
  type Lecture
} from '../shared/api'

// Custom APIs for renderer
const api: DashboardApi = {
  async getProfiles() {
    const result: ApiResult<Profile[]> = await ipcRenderer.invoke(API_CHANNELS.getProfiles)

    if (!result.ok) throw new Error(result.error.message)
    return result.data
  },

  async getDaySchedule(profileId, date) {
    const result: ApiResult<Lecture[]> = await ipcRenderer.invoke(
      API_CHANNELS.getDaySchedule,
      profileId,
      date
    )

    if (!result.ok) throw new Error(result.error.message)
    return result.data
  }
}

// Use `contextBridge` APIs to expose Electron APIs to
// renderer only if context isolation is enabled, otherwise
// just add to the DOM global.
if (process.contextIsolated) {
  try {
    contextBridge.exposeInMainWorld('electron', electronAPI)
    contextBridge.exposeInMainWorld('api', api)
  } catch (error) {
    console.error(error)
  }
} else {
  // @ts-ignore (define in dts)
  window.electron = electronAPI
  // @ts-ignore (define in dts)
  window.api = api
}
