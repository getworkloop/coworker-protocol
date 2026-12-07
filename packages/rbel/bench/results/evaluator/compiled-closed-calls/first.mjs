// Time one requested operation after ordinary initialization in a fresh VM.
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
import {pathToFileURL} from 'node:url';
import {resolve} from 'node:path';
const [pkg, path, op, seed, next = 'coin'] = process.argv.slice(2);
const {WasmValues} = await import(pathToFileURL(resolve(pkg, 'literate/wasm-values.mjs')));
const wasm = new WebAssembly.Module(readFileSync(path));
const vm = new WasmValues(wasm, {pairCells: 4194304, randomSeed: BigInt(seed)});
try {
  vm.choose(vm.encode('init'));
  const h = vm.exports, input = vm.encode(op);
  const read = k => h['region_residual_' + k]?.value ?? 0;
  const calls = read('calls'), misses = read('misses');
  const start = performance.now(), value = vm.choose(input), ms = performance.now() - start;
  const result = vm.decode(value), hits = read('calls') - calls, fallbacks = read('misses') - misses;
  const following = Array.from({length: 8}, () => vm.decode(vm.choose(vm.encode(next))));
  const digest = createHash('sha256').update(JSON.stringify({result, following})).digest('hex');
  console.log(JSON.stringify({op, seed, ms, hits, fallbacks, digest}));
} finally {
  vm.destroy();
}
