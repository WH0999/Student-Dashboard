import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import ts from 'typescript'

const source = await readFile(
  new URL('../src/renderer/src/utils/scheduleDate.ts', import.meta.url),
  'utf8'
)
const { outputText } = ts.transpileModule(source, {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext }
})
const { getScheduleDate } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`
)

for (const [description, timestamp, expected] of [
  ['before Berlin winter midnight', '2026-10-30T22:59:59Z', '2026-10-30'],
  ['at Berlin winter midnight', '2026-10-30T23:00:00Z', '2026-10-31'],
  ['before Berlin summer midnight', '2026-07-01T21:59:59Z', '2026-07-01'],
  ['at Berlin summer midnight', '2026-07-01T22:00:00Z', '2026-07-02'],
  ['at the year boundary', '2026-12-31T23:00:00Z', '2027-01-01'],
  ['on leap day', '2028-02-28T23:00:00Z', '2028-02-29'],
  ['before the autumn clock change', '2026-10-25T00:59:59Z', '2026-10-25'],
  ['after the autumn clock change', '2026-10-25T01:00:00Z', '2026-10-25'],
  ['with an explicit non-Berlin offset', '2026-10-30T18:00:00-05:00', '2026-10-31']
]) {
  test(`formats the schedule date ${description}`, () => {
    assert.equal(getScheduleDate(Date.parse(timestamp)), expected)
  })
}
