import { ipcMain, type BrowserWindow } from 'electron'
import { API_CHANNELS, type ApiResult, type Lecture } from '../shared/api'
import { getDaySchedule } from './backend/schedule'

export function registerScheduleHandlers(window: BrowserWindow, rendererUrl: string): void {
  ipcMain.handle(
    API_CHANNELS.getDaySchedule,
    async (event, profileId: unknown, date: unknown): Promise<ApiResult<Lecture[]>> => {
      const senderFrame = event.senderFrame
      const senderUrl = senderFrame?.url.split('#')[0]

      if (
        event.sender !== window.webContents ||
        senderFrame !== window.webContents.mainFrame ||
        senderUrl !== rendererUrl.split('#')[0]
      ) {
        return {
          ok: false,
          error: {
            code: 'forbidden',
            message: 'Dieser Stundenplanzugriff ist nicht erlaubt.'
          }
        }
      }

      if (typeof profileId !== 'number' || typeof date !== 'string') {
        return {
          ok: false,
          error: {
            code: 'invalid-request',
            message: 'Profil-ID oder Datum hat einen ungültigen Datentyp.'
          }
        }
      }

      return getDaySchedule(profileId, date)
    }
  )

  window.once('closed', () => {
    ipcMain.removeHandler(API_CHANNELS.getDaySchedule)
  })
}
