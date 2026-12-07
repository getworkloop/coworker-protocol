import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {WasmValues} from '../../literate/wasm-values.mjs';

const pair = (a, b) => ({pair: [a, b]});
const cases = {
  during: [pair('b', 'a'), ['second', 'first']],
  fold: [pair('tag', 'a'), pair('tag', 'b'), 'c'],
  typed: ['head', ['head']],
  shadow: 'captured-scope',
  helper: null,
};
const module = new WebAssembly.Module(readFileSync(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), []);
for (const [name, expected] of Object.entries(cases)) {
  const vm = new WasmValues(module, {pairCells: 4194304, randomSeed: 0n});
  try {
    vm.choose(vm.encode('init'));
    const calls = vm.exports.region_calls.value;
    const result = vm.decode(vm.choose(vm.encode(name)));
    assert.deepEqual(result, expected, name);
    assert.ok(vm.exports.region_calls.value > calls, name + ' must exercise compiled Bel');
  } finally { vm.destroy(); }
}
console.log('Passed all five compiled calling and mutation probes.');
