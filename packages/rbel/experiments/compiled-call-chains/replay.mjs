import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {WasmValues} from '../../literate/wasm-values.mjs';

const module = new WebAssembly.Module(readFileSync(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const expected = {
  fresh: [null, 't', 't', null, 't', 't', 'tag'],
  local: [null, 't', null, 't'],
  global: ['before', 'after'],
  effect: [['a'], ['a'], ['a']],
  rand: [null, null, 't', null],
  edit: 'edited',
};

for (const [operation, value] of Object.entries(expected)) {
  const vm = new WasmValues(module, {pairCells: 4194304, randomSeed: 99n});
  try {
    assert.equal(vm.decode(vm.choose(vm.encode('init'))), null);
    const hits = vm.exports.region_cached.value;
    assert.deepEqual(vm.decode(vm.choose(vm.encode(operation))), value, operation);
    if (['fresh', 'global', 'edit'].includes(operation)) {
      assert.ok(vm.exports.region_cached.value > hits, 'expected call reuse during ' + operation);
    }
  } finally {
    vm.destroy();
  }
}
console.log('Passed all six call reuse probes.');
