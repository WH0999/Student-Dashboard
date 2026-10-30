import { ipcMain, type BrowserWindow } from 'electron'
import { API_CHANNELS, type ApiResult, type Profile } from '../shared/api'
import { getProfiles } from './backend/profiles'

export function registerProfileHandlers(window: BrowserWindow, rendererUrl: string): void {
  ipcMain.handle(API_CHANNELS.getProfiles, async (event): Promise<ApiResult<Profile[]>> => {
    const senderFrame = event.senderFrame
    const senderUrl = senderFrame?.url.split('#')[0]
    if (
      event.sender !== window.webContents ||
      senderFrame !== window.webContents.mainFrame ||
      senderUrl !== rendererUrl.split('#')[0]
    ) {
      return {
        ok: false,
        error: { code: 'forbidden', message: 'Dieser Profilzugriff ist nicht erlaubt.' }
      }
    }

    return getProfiles()
  })

  window.once('closed', () => ipcMain.removeHandler(API_CHANNELS.getProfiles))
}
