import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {WasmValues} from '../../literate/wasm-values.mjs';

const paths = process.argv.slice(2);
assert.equal(paths.length, 2, 'pass the reference and candidate Wasm files');

const captures = [['left', 'a'], ['right', 'a'], ['left', 'c'], ['right', 'd']];
const cases = [
  ['captures', captures],
  ['nested-captures', [['left', 'b', 'a'], ['right', 'd', 'c']]],
  ['edit', [['live', 'a'], ['live', 'edited']]],
  ['captures', captures],
  ['swap', ['b', 'c', 'a']],
  ['reverse', Array.from('elba', char => ({char}))],
];

for (const path of paths) {
  const module = new WebAssembly.Module(readFileSync(path));
  const vm = new WasmValues(module, {pairCells: 4194304, randomSeed: 0n});
  try {
    vm.choose(vm.encode('init'));
    for (const [op, expected] of cases) {
      const value = vm.choose(vm.encode(op));
      assert.deepEqual(vm.decode(value), expected, op);
    }
  } finally {
    vm.destroy();
  }
}
console.log('Both builds passed all six calls, including the edit and restoration.');
