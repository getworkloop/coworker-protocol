import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';

const [pkg, file, name] = process.argv.slice(2);
const {WasmValues} = await import(pathToFileURL(resolve(pkg, 'literate/wasm-values.mjs')));
const module = new WebAssembly.Module(readFileSync(file));
const vm = new WasmValues(module, {pairCells: 4194304, randomSeed: 0n});
const h = vm.exports;
const rational = n => [n < 0 ? '-' : '+', Array(Math.abs(n)).fill('t'), ['t']];
const expected = {
  swap: ['b', 'c', 'a'],
  power: ['lit', 'num', rational(-46), rational(9)],
  fraction: ['lit', 'num', rational(1), ['+', null, ['t']]],
  walk: 'odd',
};
const metric = name => h['region_' + name].value;
try {
  vm.choose(vm.encode('init'));
  const args = vm.list(vm.encode('sample'));
  vm.withRoots([args], () => {
    const counter = h.pair_checks;
    let checks;
    function sample() {
      const before = counter?.value;
      const start = performance.now();
      const result = h.choose_args(args);
      const ms = performance.now() - start;
      if (counter && checks === undefined) checks = counter.value - before;
      vm.checkCompletion();
      assert.deepEqual(vm.decode(result), expected[name]);
      return ms;
    }
    const before = ['spec_attempt', 'spec_hit', 'trial_steps'].map(metric);
    const first = sample();
    const [attempts, hits, steps] = ['spec_attempt', 'spec_hit', 'trial_steps']
      .map((name, i) => metric(name) - before[i]);
    const warm = [];
    for (let i = 0; i < 8; i++) {
      const ms = sample();
      if (i >= 3) warm.push(ms);
    }
    console.log(JSON.stringify({first, warm, attempts, hits, steps, checks}));
  });
} finally {
  vm.destroy();
}
