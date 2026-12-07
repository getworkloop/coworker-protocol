import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { WasmValues } from '../../literate/wasm-values.mjs';

const paths = process.argv.slice(2);
assert.equal(paths.length, 2, 'pass reference and candidate modules');
const modules = paths.map((path) => new WebAssembly.Module(readFileSync(path)));
const cases = [
  'typed',
  'flow',
  'shadow',
  'shared',
  'sequence',
  'cycle',
  'order',
  'shadow-list',
];
const seeds = [0, 42, 99];
function run(module, op, seed) {
  const vm = new WasmValues(module, {
    pairCells: 4194304,
    randomSeed: BigInt(seed),
  });
  try {
    const call = (key) => vm.choose(vm.encode(key));
    call('init');
    const result = call(op);
    const value = op === 'cycle'
      ? vm.withRoots([result], () => {
        const mem = new DataView(vm.exports.memory.buffer);
        assert.ok(vm.exports.pair_valid(result));
        return [
          vm.decode(mem.getInt32(result, true)),
          mem.getInt32(result + 4, true) === result,
        ];
      })
      : vm.decode(result);
    return {
      value,
      following: Array.from({ length: 12 }, () => vm.decode(call('coin'))),
    };
  } finally {
    vm.destroy();
  }
}
const expected = {
  typed: 'caught',
  shadow: ['inside', 'ok'],
  cycle: ['x', true],
  order: ['a', 'b', 'b'],
  'shadow-list': 'changed',
};
for (const seed of seeds) {
  for (const op of cases) {
    const reference = run(modules[0], op, seed),
      actual = run(modules[1], op, seed);
    if (op in expected) assert.deepEqual(reference.value, expected[op], op);
    assert.deepEqual(actual, reference, op + ' seed ' + seed);
  }
}
console.log(
  JSON.stringify(
    {
      cases,
      seeds,
      followingCoinsPerCase: 12,
      comparisons: cases.length * seeds.length,
    },
    null,
    2,
  ),
);
