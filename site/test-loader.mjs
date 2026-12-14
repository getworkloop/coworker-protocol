import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {transformSync} from 'esbuild'

const read = path => readFileSync(new URL(path, import.meta.url))
const {code} = transformSync(read('./tools/runtime.ts'), {loader:'ts', format:'esm'})
const {RbelRuntime} = await import('data:text/javascript,'+encodeURIComponent(code))
const wasm = read('../infra/cloudflare/public/_rbel/rbel.wasm')
const files = new Map([
  ['nested/page.bel', '(load "~@/shared.bel")'],
  ['shared.bel', '(namespace shared) (set value 40) (export value)'],
  ['nested/pkg/MAIN.rbel.md', '```rbel code\n(load "./part.bel")\n```'],
  ['nested/pkg/part.bel', '(namespace part) (set value 2) (export value)'],
])
const runtime = await RbelRuntime.create(wasm, files)
runtime.documentReplInit('~@/nested/page.bel')
const submit = expression => runtime.documentReplSubmit(expression).lines.join('\n')
assert.equal(submit('(load "./pkg")'), '=> nil')
assert.equal(submit('(+ shared/value part/value)'), '=> 42')
for (const path of ['../shared.bel', '~@/nested/../shared.bel']) {
  assert.match(submit('(load "'+path+'")'), /invalid source path/)
}
