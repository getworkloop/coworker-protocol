// Exercise the generated call inside a program that has a real decision table.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const [pkg, reference, candidate] = process.argv.slice(2);
const {WasmValues} = await import(pathToFileURL(resolve(pkg, 'literate/wasm-values.mjs')));
const modules = [reference, candidate].map(f => new WebAssembly.Module(readFileSync(f)));
function check(module, settings, seed) {
  let vm, phase = 'initialize', old = 0;
  const count = () => vm?.exports.region_residual_calls?.value ?? 0;
  try {
    vm = new WasmValues(module, {pairCells: 4194304, randomSeed: BigInt(seed), ...settings});
    const call = name => vm.choose(vm.encode(name));
    call('init');
    phase = 'first expression';
    old = count();
    const value = vm.decode(call('collect'));
    const following = Array.from({length: 8}, () => vm.decode(call('next')));
    return {value: {value, following}, hits: count() - old};
  } catch (error) {
    const e = error.rbel;
    return {value: {phase, error: e ? {status: e.status, kind: e.kind, site: e.site, name: e.name, payload: e.payload}
                                   : error.message}, hits: count() - old};
  } finally {
    vm?.destroy();
  }
}
const rows = [];
for (const settings of [{}, {rootSlots: 32768}, {callLimit: 256}, {pairCells: 262144},
                        {rootSlots: 2048, callLimit: 32}, {pairCells: 120000, rootSlots: 512, callLimit: 16}]) {
  for (const seed of [0, 57]) {
    const [stock, trial] = modules.map(module => check(module, settings, seed));
    assert.deepEqual(trial.value, stock.value);
    assert.equal(trial.hits, Object.keys(settings).length ? 0 : 8);
    rows.push({settings, seed, hits: trial.hits, outcome: trial.value.error ? trial.value.phase : 'returned'});
  }
}
console.log(JSON.stringify(rows, null, 2));
