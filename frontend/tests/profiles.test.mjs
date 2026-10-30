import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import ts from 'typescript'

// Compile the real HTTP client without Electron or an additional test dependency.
const source = await readFile(new URL('../src/main/backend/profiles.ts', import.meta.url), 'utf8')
const { outputText } = ts.transpileModule(source, {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext }
})
const { getProfiles } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`
)

const profile = {
  id: 7,
  name: 'Testprofil',
  dhbw: 'Mannheim',
  course: 'TINF26',
  home_station_id: '8000244'
}

test('loads the documented profile model from the fixed local endpoint', async () => {
  const result = await getProfiles(async (url, options) => {
    assert.equal(url, 'http://127.0.0.1:8081/profiles')
    assert.equal(options.headers.Accept, 'application/json')
    assert.equal(options.redirect, 'error')
    assert.ok(options.signal instanceof AbortSignal)
    return Response.json([profile])
  })
  assert.deepEqual(result, { ok: true, data: [profile] })
})

test('treats an empty list as success', async () => {
  assert.deepEqual(await getProfiles(async () => Response.json([])), { ok: true, data: [] })
})

test('preserves HTTP status even when the error body is empty', async () => {
  const result = await getProfiles(async () => new Response(null, { status: 500 }))
  assert.equal(result.ok, false)
  assert.equal(result.error.code, 'http')
  assert.equal(result.error.status, 500)
})

test('handles an unreachable backend', async () => {
  const result = await getProfiles(async () => {
    throw new TypeError('fetch failed')
  })
  assert.equal(result.error.code, 'network')
})

test('reports a timeout separately from a network error', async () => {
  const result = await getProfiles(async () => {
    throw new DOMException('Timed out', 'TimeoutError')
  })
  assert.equal(result.error.code, 'timeout')
})

test('also recognizes a timeout while reading the response body', async () => {
  const result = await getProfiles(async () => ({
    ok: true,
    headers: new Headers({ 'content-type': 'application/json' }),
    json: async () => {
      throw new DOMException('Aborted', 'AbortError')
    }
  }))
  assert.equal(result.error.code, 'timeout')
})

test('rejects non-JSON success responses', async () => {
  const result = await getProfiles(async () => new Response('Service ready'))
  assert.equal(result.error.code, 'invalid-response')
})

test('rejects malformed JSON', async () => {
  const result = await getProfiles(
    async () =>
      new Response('{', {
        headers: { 'content-type': 'application/json' }
      })
  )
  assert.equal(result.error.code, 'invalid-response')
})

for (const [description, data] of [
  ['a wrapper instead of an array', { data: [profile] }],
  ['a missing required field', [{ id: 7, name: 'Testprofil' }]],
  ['a non-string field', [{ ...profile, course: null }]],
  ['an unsafe integer ID', [{ ...profile, id: Number.MAX_SAFE_INTEGER + 1 }]],
  ['a non-positive ID', [{ ...profile, id: 0 }]],
  ['a null array entry', [null]]
]) {
  test(`rejects ${description}`, async () => {
    const result = await getProfiles(async () => Response.json(data))
    assert.equal(result.error.code, 'invalid-response')
  })
}
