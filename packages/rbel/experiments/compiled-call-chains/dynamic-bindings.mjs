import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {WasmValues} from '../../literate/wasm-values.mjs';

const expected = {
  shadow: [['outer', 'inner', 'outer'], 'lexical'],
  operator: ['left', ['right'], 'left'],
  cache: ['red', 'blue', 'red'],
  write: ['before', 'after'],
  identity: ['t', null],
  depth: 'deep',
  handler: ['handled', 'after'],
};

for (const file of process.argv.slice(2)) {
  const module = new WebAssembly.Module(readFileSync(file));
  let compiledReturns = 0;
  for (const [operation, result] of Object.entries(expected)) {
    const vm = new WasmValues(module, {pairCells: 4194304, randomSeed: 0n});
    try {
      vm.choose(vm.encode('init'));
      const counter = vm.exports.region_dynamic_returns;
      const initial = counter?.value ?? 0;
      assert.deepEqual(vm.decode(vm.choose(vm.encode(operation))), result, operation);
      compiledReturns += (counter?.value ?? 0) - initial;
    } finally {
      vm.destroy();
    }
  }
  if (WebAssembly.Module.exports(module).some(({name}) => name === 'region_dynamic_returns')) {
    assert.ok(compiledReturns > 0, 'compiled code must return inside a dynamic scope');
  }
  console.log(JSON.stringify({cases: Object.keys(expected), compiledReturns}));
}
