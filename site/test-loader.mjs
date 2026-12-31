import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {transformSync} from 'esbuild'

const read = path => readFileSync(new URL(path, import.meta.url))
const {code} = transformSync(read('./tools/runtime.ts'), {loader:'ts', format:'esm'})
const {RbelRuntime} = await import('data:text/javascript,'+encodeURIComponent(code))
const wasm = read('../infra/cloudflare/public/_rbel/rbel.wasm')
const pack = read('../areas/rbel/integrations/typescript/fixtures/read-text.rbel.md').toString()
const assets = await RbelRuntime.create(wasm, new Map([
  ['pack.rbel.md', pack],
  ['prototype.html', '<html>雪😀</html>'],
]), {resources: new Map([['html', 'prototype.html']])})
assets.documentReplInit('~@/pack.rbel.md')
assert.deepEqual(assets.documentReplSubmit('prototype-html').lines, ['=> "<html>雪😀</html>"'])

const files = new Map([
  ['folder', null],
  ['empty.bel', ''],
  ['nested/page.bel', '(require "~@/shared.bel")'],
  ['shared.bel', '(namespace shared) (set value 40) (export value)'],
  ['nested/pkg/MAIN.rbel.md', '```rbel code\n(require "./part.bel")\n```'],
  ['nested/pkg/part.bel', '(namespace part) (set value 2) (export value)'],
])
const runtime = await RbelRuntime.create(wasm, files)
assert.ok(WebAssembly.Module.exports(new WebAssembly.Module(wasm))
  .some(item => item.name === 'rbel_document_repl_texts' && item.kind === 'function'))
assert.throws(() => runtime.documentReplSubmit('nil'), /not initialized/)
const {parse, stringify} = JSON
let view
try {
  JSON.parse = JSON.stringify = () => { throw Error('JSON during REPL source load') }
  assert.throws(() => runtime.documentReplInit('~@/folder'), /got a directory/)
  runtime.documentReplInit('~@/empty.bel')
  view = runtime.documentReplInit('~@/nested/page.bel')
} finally {
  JSON.parse = parse
  JSON.stringify = stringify
}
assert.deepEqual(view, {prompt:'rbel example> ', editing:''})
assert.equal(runtime.documentReplSubmit('(list').editing, '(list')
assert.deepEqual(runtime.documentReplSubmit('"café 🚀"'), {
  ...view, action:'newline', lines:['=> "café 🚀"'],
})
const submit = expression => runtime.documentReplSubmit(expression).lines.join('\n')
assert.match(submit('(require "./pkg")'), /Source unavailable/)
assert.equal(submit('(require "./pkg/MAIN.rbel.md")'), '=> nil')
assert.equal(submit('(+ shared/value part/value)'), '=> 42')
for (const path of ['../shared.bel', '~@/nested/../shared.bel']) {
  assert.match(submit('(require "'+path+'")'), /invalid source path/)
}

const company = JSON.parse(read('../infra/cloudflare/public/_rbel/company.json'))
assert.deepEqual(Object.keys(company.files), ['company.rbel.md'])
const solo = await RbelRuntime.create(wasm, new Map(Object.entries(company.files)))
solo.documentReplInit(company.entry)
const run = expression => solo.documentReplSubmit(expression).lines.join('\n')
assert.equal(run('company/ledger'), '=> (((payment 42) (amount 125)) ((payment 41) (amount 100)))')
assert.equal(run('(company/refund-needs-approval? 100)'), '=> nil')
assert.equal(run('(company/refund-needs-approval? 101)'), '=> t')
for (const name of ['cwp/define--pack', 'cwr/create--graph', 'cwr/adapters/software/run--action']) {
  assert.equal(run('(if '+name+' 1 0)'), '=> 1')
}
