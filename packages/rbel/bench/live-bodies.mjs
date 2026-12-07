import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync, readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {WasmValues} from '../literate/wasm-values.mjs';

const path = relative => fileURLToPath(new URL(relative, import.meta.url));
const bundle = path('../target/rbel-wasm-bootstrap/');
const output = path('../target/bench/live-bodies/');
let wasm = process.argv[2];
if (!wasm) {
  mkdirSync(output, {recursive: true});
  wasm = output + 'edit.wasm';
  execFileSync(bundle + 'bin/rbel', ['emit', path('live-edit.rbel'), '-o', output + 'edit.wat']);
  execFileSync(bundle + 'libexec/rbel/wat2wasm', [output + 'edit.wat', '-o', wasm]);
}
const module = new WebAssembly.Module(readFileSync(wasm));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const beforeEdit = {pair: [[{pair: ['head', 'tail']}], 'tail']};
function sample(vm, op, count = 1) {
  const exports = vm.exports;
  const input = vm.encode(op);
  return vm.withRoots([input], () => {
    const linked = exports.live_recompiles.value, direct = exports.live_direct_calls.value;
    const aot = exports.live_aot_hits.value, reused = exports.live_linked_hits.value;
    const start = performance.now();
    let result;
    for (let i = 0; i < count; i++) result = vm.choose(input);
    const ms = (performance.now() - start) / count;
    return {value: vm.decode(result), ms, calls: count, links: exports.live_recompiles.value - linked,
      directCalls: exports.live_direct_calls.value - direct, aot: exports.live_aot_hits.value - aot,
      linkedCalls: exports.live_linked_hits.value - reused};
  });
}
function trial(during) {
  const vm = new WasmValues(module, {randomSeed: 0n});
  try {
    assert.deepEqual(sample(vm, 'read').value, beforeEdit);
    const stable = sample(vm, 'read', 200);
    assert.deepEqual(stable.value, beforeEdit);
    assert.ok(stable.aot > 0);
    assert.equal(stable.links, 0);
    if (!during) sample(vm, 'edit');
    const changed = sample(vm, during ? 'during' : 'read');
    assert.equal(changed.value, 't');
    assert.ok(changed.links >= 1);
    assert.ok(changed.linkedCalls >= 1);
    if (during) assert.deepEqual(sample(vm, 'count').value, ['once']);
    const reused = sample(vm, 'read', 200);
    assert.equal(reused.value, 't');
    assert.equal(reused.links, 0);
    assert.ok(reused.linkedCalls >= 200);
    const callback = sample(vm, 'callback');
    assert.equal(callback.value, 'tail');
    assert.ok(callback.directCalls >= 2);
    return {stable, changed, reused, callback};
  } finally { vm.destroy(); }
}
// A standalone embedder can run the same module without attaching a linker.
const standalone = new WasmValues(module, {randomSeed: 0n, liveBodies: false});
try {
  standalone.exports.rbel_live_mode(1);
  assert.deepEqual(sample(standalone, 'read').value, beforeEdit);
  assert.equal(sample(standalone, 'during').value, 't');
  assert.deepEqual(sample(standalone, 'count').value, ['once']);
  assert.equal(standalone.exports.live_recompiles.value, 0);
} finally { standalone.destroy(); }

console.log(JSON.stringify({betweenCalls: trial(false), duringOperand: trial(true)}, null, 2));

