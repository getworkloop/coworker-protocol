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
assert.match(submit('(load "./pkg")'), /Source unavailable/)
assert.equal(submit('(load "./pkg/MAIN.rbel.md")'), '=> nil')
assert.equal(submit('(+ shared/value part/value)'), '=> 42')
for (const path of ['../shared.bel', '~@/nested/../shared.bel']) {
  assert.match(submit('(load "'+path+'")'), /invalid source path/)
}

const company = JSON.parse(read('../infra/cloudflare/public/_rbel/company.json'))
assert.deepEqual(Object.keys(company.files), ['company.rbel.md'])
const solo = await RbelRuntime.create(wasm, new Map(Object.entries(company.files)))
solo.documentReplInit(company.entry)
const run = expression => solo.documentReplSubmit(expression).lines.join('\n')
assert.equal(run('company/decision'), '=> founder')
assert.equal(run('company/ledger'), '=> (((payment 42) (amount 125)) ((payment 41) (amount 100)))')
assert.equal(run('(company/refund-needs-approval? 100)'), '=> nil')
assert.equal(run('(company/refund-needs-approval? 101)'), '=> t')
for (const name of ['cwp/define--pack', 'cwr/create--graph', 'cwr/adapters/software/run--action']) {
  assert.equal(run('(if '+name+' 1 0)'), '=> 1')
}

const edited = company.files['company.rbel.md'].replace('(> amount 100)', '(> amount 150)')
const changed = await RbelRuntime.create(wasm, new Map([['company.rbel.md', edited]]))
changed.documentReplInit(company.entry)
assert.deepEqual(changed.documentReplSubmit('company/decision').lines, ['=> support'])
assert.deepEqual(changed.documentReplSubmit('company/ledger').lines, [run('company/ledger')])

const editor = read('../infra/cloudflare/public/company/edit/index.html').toString()
const examples = [...company.files['company.rbel.md'].matchAll(/^```rbel example=([\w-]+)/gm)]
assert.ok(examples.length > 0)
for (const [, name] of examples) {
  assert.ok(editor.includes(`id="edit-example-${name}">Example · ${name}<textarea`), name)
}
