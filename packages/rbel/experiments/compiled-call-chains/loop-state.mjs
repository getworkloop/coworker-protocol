import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {WasmValues} from '../../literate/wasm-values.mjs';

const [reference, candidate] = process.argv.slice(2);
assert.ok(reference && candidate, 'pass the reference and candidate Wasm paths');

function evaluate(module, operations) {
  const vm = new WasmValues(module, {pairCells: 4194304, randomSeed: 0n});
  try {
    const run = op => vm.decode(vm.choose(vm.encode(op)));
    assert.equal(run('init'), null);
    return operations.map(run);
  } finally {
    vm.destroy();
  }
}

const cases = [
  {
    name: 'a resumed collector sees all updates to its captured binding',
    operations: ['collect', 'resume', 'resume'],
    expected: [
      ['first', 'second'],
      ['first', 'second', 'again', 'second'],
      ['first', 'second', 'again', 'second', 'again', 'second'],
    ],
  },
  {
    name: 'the collector uses the macro installed by its callback',
    operations: ['edit'],
    expected: [null],
  },
];
for (const file of [reference, candidate]) {
  const module = new WebAssembly.Module(readFileSync(file));
  for (const {name, operations, expected} of cases) {
    assert.deepEqual(evaluate(module, operations), expected, name);
  }
}
console.log('Passed continuation re-entry and macro replacement on both modules.');
