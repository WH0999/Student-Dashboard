import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { fileURLToPath } from 'node:url'
import electronPath from 'electron'

const environment = { ...process.env }
delete environment.ELECTRON_RUN_AS_NODE

const child = spawn(
  electronPath,
  [fileURLToPath(new URL('./timetable.electron.mjs', import.meta.url))],
  { env: environment, stdio: 'inherit', windowsHide: true }
)
const [code] = await once(child, 'exit')
process.exitCode = code ?? 1
