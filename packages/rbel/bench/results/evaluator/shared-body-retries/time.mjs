import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {WasmValues} from '../../../../literate/wasm-values.mjs';

const [operation, wasm, groupsFile] = process.argv.slice(2);
assert.ok((operation === 'swap' || (operation === 'bel' && !groupsFile)) && wasm,
  'usage: node time.mjs bel|swap MODULE.wasm [GUIDE-GROUPS.json]');

const reversed = Array.from('elba', char => ({char}));
let input = ['rev', Array.from('able', char => ({char}))];
let initial = input;
let expected = reversed;
if (operation === 'swap') {
  input = 'swap';
  initial = 'init';
  expected = ['b', 'c', 'a'];
  if (groupsFile) {
    const examples = JSON.parse(readFileSync(groupsFile, 'utf8')).flat();
    const swap = examples.filter(row => /(?:^|\/)bel\.rbel\.md:\d+$/.test(row.location)
      && row.expression?.includes('(swap x y z)'));
    assert.equal(swap.length, 1, 'expected one three-way swap in the Bel guide');
    input = swap[0].selector;
    const setup = examples.find(row => row.name === 'benchmark-only-world-initialization');
    assert.ok(setup, 'guide groups must include the initialization example');
    initial = setup.selector;
  }
}

const module = new WebAssembly.Module(readFileSync(wasm));
const vm = new WasmValues(module, {pairCells: 4194304, randomSeed: 0n});
try {
  const first = vm.choose(vm.encode(initial));
  if (operation === 'bel') assert.deepEqual(vm.decode(first), reversed);
  if (groupsFile) assert.equal(first, 1);
  const argument = vm.encode(input);
  vm.withRoots([argument], () => {
    const exports = vm.exports;
    const fields = ['region_spec_attempt', 'region_spec_hit', 'region_spec_waste', 'region_trial_steps'];
    const before = fields.map(key => exports[key].value);
    const live = exports.stat_live_cells(), reclaimed = exports.stat_reclaimed_cells();
    function sample() {
      const start = performance.now();
      const value = vm.choose(argument);
      return {ms: performance.now() - start, value};
    }
    function checked(sample) {
      if (groupsFile) assert.equal(sample.value, 1);
      else assert.deepEqual(vm.decode(sample.value), expected);
      return sample.ms;
    }
    const firstCall = sample();
    const pairs = exports.stat_live_cells() - live + ((exports.stat_reclaimed_cells() - reclaimed) >>> 0);
    const counters = Object.fromEntries(fields.map((key, i) => [key, exports[key].value - before[i]]));
    const record = {firstMs: checked(firstCall), pairs, counters};
    if (operation === 'swap') {
      for (let i = 0; i < 24; i++) checked(sample());
      const samples = Array.from({length: 21}, () => checked(sample()));
      record.warmMedianMs = samples.slice().sort((a, b) => a - b)[10];
      record.warmSamplesMs = samples;
    }
    console.log(JSON.stringify(record));
  });
} finally {
  vm.destroy();
}
