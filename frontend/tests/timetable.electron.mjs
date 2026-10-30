import assert from 'node:assert/strict'
import { setTimeout as delay } from 'node:timers/promises'
import { app, BrowserWindow } from 'electron'

const requestedDates = []
let phase = 'midnight'
let finishMidnightRequest
let finishLateRequest

function lecture(name, date) {
  return {
    name,
    startTime: `${date}T08:00:00+01:00`,
    endTime: `${date}T09:30:00+01:00`,
    lecturer: null,
    rooms: [],
    type: null,
    course: null
  }
}

// Keep the real preload/IPC/HTTP client path, but isolate all backend responses.
globalThis.fetch = async (input) => {
  const url = new URL(String(input))
  assert.equal(url.origin, 'http://127.0.0.1:8081')
  if (url.pathname === '/profiles') {
    return Response.json([
      { id: 7, name: 'Testprofil', dhbw: 'Mannheim', course: 'TEST', home_station_id: 'test' }
    ])
  }

  assert.equal(url.pathname, '/profiles/7/schedule/day')
  const date = url.searchParams.get('date')
  requestedDates.push(date)

  if (date === '2026-10-30') {
    return Response.json([lecture('Vorlesung Vortag', date)])
  }
  if (date === '2026-10-31' && phase === 'midnight') {
    return new Promise((resolve) => {
      finishMidnightRequest = resolve
    })
  }
  if (date === '2026-10-31' && phase === 'late') {
    return new Promise((resolve) => {
      finishLateRequest = resolve
    })
  }
  if (date === '2026-11-01' && phase === 'error') {
    return new Response(null, { status: 502 })
  }
  if (date === '2026-11-01' && phase === 'empty') {
    return Response.json([])
  }

  throw new Error(`Unexpected schedule request: ${date}, phase ${phase}`)
}

async function waitFor(check, description) {
  const deadline = Date.now() + 10_000
  while (Date.now() < deadline) {
    if (await check()) return
    await delay(50)
  }
  throw new Error(`Timed out: ${description}`)
}

const watchdog = setTimeout(() => {
  console.error('Timetable integration test timed out.')
  app.exit(1)
}, 45_000)

async function run() {
  let exitCode = 1
  try {
    BrowserWindow.prototype.show = function () {
      // Keep the test window hidden.
    }
    await import('../out/main/index.js')
    await app.whenReady()
    await waitFor(() => BrowserWindow.getAllWindows().length === 1, 'dashboard window')
    const window = BrowserWindow.getAllWindows()[0]
    window.webContents.setBackgroundThrottling(false)
    const evaluate = (script) => window.webContents.executeJavaScript(script)
    const cardText = () =>
      evaluate("document.querySelector('.dashboard-timetable')?.textContent || ''")
    const cardContains = async (value) => (await cardText()).includes(value)

    await waitFor(
      async () => evaluate("document.querySelector('#dashboard-profile')?.options.length === 2"),
      'profile options'
    )
    assert.deepEqual(requestedDates, [])
    console.log('PASS: no schedule request without a selected profile')

    await evaluate(`(() => {
      window.__timetableTestNow = ${Date.parse('2026-10-30T22:59:58Z')}
      Date.now = () => window.__timetableTestNow
      const select = document.querySelector('#dashboard-profile')
      select.value = '7'
      select.dispatchEvent(new Event('change', { bubbles: true }))
    })()`)
    await waitFor(() => cardContains('Vorlesung Vortag'), 'initial schedule')
    assert.ok(requestedDates.length >= 1)
    assert.ok(requestedDates.every((date) => date === '2026-10-30'))
    console.log('PASS: Berlin date is used before local midnight')

    const initialRequestCount = requestedDates.length
    await delay(1100)
    assert.equal(requestedDates.length, initialRequestCount)
    console.log('PASS: the second timer does not refetch on the same calendar day')

    // Do not send a focus event here: the ordinary interval must detect midnight.
    await evaluate(`window.__timetableTestNow = ${Date.parse('2026-10-30T23:00:00Z')}`)
    await waitFor(() => typeof finishMidnightRequest === 'function', 'new day request')
    assert.equal(requestedDates.at(-1), '2026-10-31')
    await waitFor(() => cardContains('Stundenplan wird geladen'), 'new day loading state')
    assert.equal(await cardContains('Vorlesung Vortag'), false)
    assert.equal(
      await evaluate("document.querySelector('.dashboard-timetable__reload').disabled"),
      true
    )
    finishMidnightRequest(Response.json([lecture('Vorlesung neuer Tag', '2026-10-31')]))
    await waitFor(() => cardContains('Vorlesung neuer Tag'), 'new day schedule')
    assert.equal(requestedDates.length, initialRequestCount + 1)
    console.log('PASS: midnight triggers one refetch and immediately hides the previous day')

    phase = 'late'
    await evaluate("document.querySelector('.dashboard-timetable__reload').click()")
    await waitFor(() => typeof finishLateRequest === 'function', 'pending old day retry')
    phase = 'error'
    await evaluate(`(() => {
      window.__timetableTestNow = ${Date.parse('2026-10-31T23:00:00Z')}
      window.dispatchEvent(new Event('focus'))
    })()`)
    await waitFor(() => cardContains('HTTP 502'), 'error on the next calendar day')
    assert.equal(requestedDates.at(-1), '2026-11-01')
    assert.equal(await cardContains('Vorlesung neuer Tag'), false)
    finishLateRequest(Response.json([lecture('Verspaeteter Vortag', '2026-10-31')]))
    await delay(150)
    assert.equal(await cardContains('Verspaeteter Vortag'), false)
    assert.equal(await cardContains('HTTP 502'), true)
    console.log(
      'PASS: focus refreshes the day and late old-day responses cannot overwrite an error'
    )

    phase = 'empty'
    await evaluate("document.querySelector('.dashboard-timetable__reload').click()")
    await waitFor(
      () => cardContains('Heute sind keine Vorlesungen eingetragen'),
      'successful empty-day retry'
    )
    assert.equal(
      await evaluate("document.querySelector('.dashboard-timetable__reload').disabled"),
      false
    )
    console.log('PASS: retry after the rollover error displays an empty day correctly')
    exitCode = 0
  } catch (error) {
    console.error(error)
  } finally {
    clearTimeout(watchdog)
    app.exit(exitCode)
  }
}

void run()
