import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { access, mkdtemp, rm } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { basename, dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import electronPath from 'electron'

const backendPath = process.env.DASHBOARD_TEST_BACKEND
if (!backendPath) throw new Error('Set DASHBOARD_TEST_BACKEND to the compiled backend executable.')
await access(backendPath)

const temporaryRoot = resolve(tmpdir())
const dataDirectory = await mkdtemp(join(temporaryRoot, 'student-dashboard-profile-test-'))
// Validate the exact cleanup target before launching any processes.
if (
  dirname(resolve(dataDirectory)) !== temporaryRoot ||
  !basename(dataDirectory).startsWith('student-dashboard-profile-test-')
) {
  throw new Error('Unexpected test data directory; cleanup stopped.')
}
const environment = { ...process.env, DASHBOARD_TEST_DATA_DIR: dataDirectory }
delete environment.ELECTRON_RUN_AS_NODE

try {
  const child = spawn(
    electronPath,
    [fileURLToPath(new URL('./profiles.electron.mjs', import.meta.url))],
    {
      env: environment,
      stdio: 'inherit',
      windowsHide: true
    }
  )
  const [code] = await once(child, 'exit')
  process.exitCode = code ?? 1
} finally {
  // Only remove the validated temporary directory created by this test run.
  await rm(dataDirectory, { recursive: true, force: true })
}
