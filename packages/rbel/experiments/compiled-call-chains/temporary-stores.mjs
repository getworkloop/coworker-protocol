import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {WasmValues} from '../../literate/wasm-values.mjs';

const [reference, candidate] = process.argv.slice(2);
assert.ok(reference && candidate, 'pass the reference and candidate Wasm paths');
const modules = [reference, candidate].map(path => new WebAssembly.Module(readFileSync(path)));
const operations = ['head', 'tail', 'aliases', 'cycle', 'escape', 'published', 'private-key'];
const expected = {
  head: ['after', null],
  'private-key': 'kept',
  tail: ['before', 'after'],
  aliases: ['t', 't'],
  cycle: ['t', 'loop'],
  published: [true, ['fresh']],
};

function run(module, operation, seed) {
  const vm = new WasmValues(module, {pairCells: 4194304, randomSeed: BigInt(seed)});
  const call = name => vm.choose(vm.encode(name));
  try {
    call('init');
    const result = call(operation);
    let value;
    if (operation === 'published') {
      value = vm.withRoots([result], () => {
        assert.ok(vm.pairp(result));
        const memory = new DataView(vm.exports.memory.buffer);
        const child = memory.getInt32(result, true);
        return [child === memory.getInt32(result + 4, true), vm.decode(child)];
      });
    } else {
      value = vm.decode(result);
    }
    return {value, following: Array.from({length: 8}, () => vm.decode(call('coin')))};
  } finally {
    vm.destroy();
  }
}

for (const seed of [0, 42, 99]) {
  for (const operation of operations) {
    const [stock, tested] = modules.map(module => run(module, operation, seed));
    if (operation in expected) assert.deepEqual(stock.value, expected[operation], operation);
    assert.deepEqual(tested, stock, operation + ' seed ' + seed);
  }
}
console.log('Passed 21 comparisons of pair sharing, cycles, escaping values, private variable lookup and random state.');
