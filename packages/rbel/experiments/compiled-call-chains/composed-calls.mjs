import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {WasmValues} from '../../literate/wasm-values.mjs';

const paths = process.argv.slice(2);
assert.equal(paths.length, 2, 'pass the ordinary module and the candidate');
const modules = paths.map(path => new WebAssembly.Module(readFileSync(path)));
const cases = {
  own: 'c', alias: 'b', identity: 't', lexical: 'local', capture: ['b', 'second'],
  dynamic: 'shadow', edit: ['second'], 'after-edit': ['second'], range: 'caught',
  effect: undefined, escape: 'escaped',
};
function observe(module, name, seed, options = {}) {
  const vm = new WasmValues(module, {pairCells: 4194304, randomSeed: BigInt(seed), ...options});
  try {
    const call = key => vm.choose(vm.encode(key));
    call('init');
    if (name === 'after-edit') call('edit');
    const counter = vm.exports.region_composed_calls;
    const start = counter?.value ?? 0;
    const value = vm.decode(call(name));
    const compiled = (counter?.value ?? 0) - start;
    const following = Array.from({length: 4}, () => vm.decode(call('coin')));
    return {value, compiled, following};
  } finally {
    vm.destroy();
  }
}

const checks = [];
for (const seed of [0, 42, 99]) {
  for (const [name, expected] of Object.entries(cases)) {
    const [ordinary, candidate] = modules.map(module => observe(module, name, seed));
    if (expected !== undefined) assert.deepEqual(ordinary.value, expected, name);
    assert.deepEqual(candidate.value, ordinary.value, name);
    assert.deepEqual(candidate.following, ordinary.following, name + ' random state');
    if (['own', 'alias', 'identity', 'lexical', 'capture'].includes(name))
      assert.ok(candidate.compiled > 0, name + ' must exercise a compiled expression');
    checks.push({name, seed, compiled: candidate.compiled});
  }
}
for (const options of [{callLimit: 256}, {rootSlots: 32768}, {pairCells: 262144}]) {
  const [ordinary, candidate] = modules.map(module => observe(module, 'own', 0, options));
  assert.deepEqual(candidate, ordinary);
}
console.log(JSON.stringify({checks, constrainedCases: 3}, null, 2));
