import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { createServer } from 'node:net'
import { setTimeout as delay } from 'node:timers/promises'
import { app, BrowserWindow } from 'electron'

let backend
let backendOutput = ''

async function waitFor(check, description) {
  const deadline = Date.now() + 10_000
  while (Date.now() < deadline) {
    if (await check()) return
    await delay(100)
  }
  throw new Error(`Timed out: ${description}\n${backendOutput}`)
}

async function stopBackend() {
  if (!backend || backend.exitCode !== null || backend.signalCode !== null) return
  const stopped = once(backend, 'exit')
  backend.kill()
  await stopped
}

const watchdog = setTimeout(() => {
  backend?.kill()
  console.error('Electron profile integration test timed out.')
  app.exit(1)
}, 45_000)

async function run() {
  let exitCode = 1
  try {
    // Never use or stop an already running backend or its database.
    const portCheck = createServer()
    portCheck.listen(8081, '127.0.0.1')
    await once(portCheck, 'listening')
    await new Promise((resolve, reject) =>
      portCheck.close((error) => (error ? reject(error) : resolve()))
    )

    backend = spawn(process.env.DASHBOARD_TEST_BACKEND, [], {
      cwd: process.env.DASHBOARD_TEST_DATA_DIR,
      windowsHide: true,
      stdio: ['ignore', 'pipe', 'pipe']
    })
    backend.on('error', (error) => {
      backendOutput += error.message
    })
    backend.stdout.on('data', (chunk) => {
      backendOutput += chunk.toString()
    })
    backend.stderr.on('data', (chunk) => {
      backendOutput += chunk.toString()
    })

    await waitFor(async () => {
      try {
        return (await fetch('http://127.0.0.1:8081/profiles')).ok
      } catch {
        return false
      }
    }, 'isolated backend startup')

    // Exercise the built production app without showing a desktop window.
    BrowserWindow.prototype.show = function () {
      // Keep the integration window hidden.
    }
    await import('../out/main/index.js')
    await app.whenReady()
    await waitFor(() => BrowserWindow.getAllWindows().length === 1, 'dashboard window creation')
    const window = BrowserWindow.getAllWindows()[0]
    const evaluate = (script) => window.webContents.executeJavaScript(script)

    await waitFor(
      async () =>
        evaluate(
          "document.querySelector('.profile-selector')?.textContent.includes('Noch keine Profile')"
        ),
      'empty profile UI'
    )
    assert.deepEqual(await evaluate('window.api.getProfiles()'), [])
    console.log('PASS: empty profile list through renderer, preload, IPC and Rust API')

    const createdProfiles = []
    for (const name of ['Testprofil A', 'Testprofil B']) {
      const response = await fetch('http://127.0.0.1:8081/profiles', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          name,
          dhbw: 'Mannheim',
          course: 'TINF26',
          home_station_id: '8000244'
        })
      })
      assert.equal(response.status, 201)
      createdProfiles.push(await response.json())
    }

    await evaluate("document.querySelector('.profile-selector__reload').click()")
    await waitFor(
      async () => evaluate("document.querySelector('#dashboard-profile')?.options.length === 3"),
      'loaded profile options'
    )
    const profiles = await evaluate('window.api.getProfiles()')
    assert.equal(profiles.length, 2)
    assert.deepEqual(
      new Set(profiles.map((profile) => profile.name)),
      new Set(['Testprofil A', 'Testprofil B'])
    )
    await evaluate(`(() => {
    const select = document.querySelector('#dashboard-profile')
    select.value = '${createdProfiles[1].id}'
    select.dispatchEvent(new Event('change', { bubbles: true }))
  })()`)
    assert.equal(
      await evaluate("document.querySelector('#dashboard-profile').value"),
      String(createdProfiles[1].id)
    )
    console.log('PASS: actual profiles loaded, rendered and selected')

    await stopBackend()
    await evaluate("document.querySelector('.profile-selector__reload').click()")
    await waitFor(
      async () =>
        evaluate(
          "document.querySelector('.profile-selector [role=alert]')?.textContent.includes('nicht erreichbar')"
        ),
      'backend failure UI'
    )
    console.log('PASS: backend shutdown produces a visible retryable error')

    await window.loadURL('about:blank')
    assert.match(
      await evaluate('window.api.getProfiles().catch(error => error.message)'),
      /nicht erlaubt/
    )
    console.log('PASS: IPC rejects requests after navigation away from the application')
    exitCode = 0
  } catch (error) {
    console.error(error)
  } finally {
    clearTimeout(watchdog)
    await stopBackend()
    app.exit(exitCode)
  }
}

// Let Electron finish evaluating the entry module before waiting for app readiness.
void run()
