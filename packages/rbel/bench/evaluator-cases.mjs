// Run with Node after make bootstrap. An optional Wasm path compares the same
// workload on a candidate module. The second argument selects the random seed.
// Pass --first=character or --first=digits to run that expression immediately
// after initialization. --time-link also reports time spent in the host linker.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync, readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {WasmValues} from '../literate/wasm-values.mjs';

const path = relative => fileURLToPath(new URL(relative, import.meta.url));
const output = path('../target/bench/evaluator-cases/');
const bundle = path('../target/rbel-wasm-bootstrap/');
let wasm = process.argv[2];
if (!wasm) {
  mkdirSync(output, {recursive: true});
  wasm = output + 'cases.wasm';
  execFileSync(bundle + 'bin/rbel', ['emit', path('evaluator-cases.rbel'), '-o', output + 'cases.wat']);
  execFileSync(bundle + 'libexec/rbel/wat2wasm', [output + 'cases.wat', '-o', wasm]);
}

const seed = BigInt(process.argv[3] ?? 0);
const first = process.argv.slice(4).find(arg => arg.startsWith('--first='))?.slice(8);
if (first !== undefined && !['character', 'digits'].includes(first)) {
  throw new Error('--first accepts character or digits');
}
let state = seed;
const u64 = x => BigInt.asUintN(64, x);
function coin() {
  state = u64(state + 0x9e3779b97f4a7c15n);
  let z = u64((state ^ (state >> 30n)) * 0xbf58476d1ce4e5b9n);
  z = u64((z ^ (z >> 27n)) * 0x94d049bb133111ebn);
  return (z ^ (z >> 31n)) >> 63n ? 't' : null;
}
function digit() {
  let value;
  do {
    value = 0;
    for (let i = 0; i < 4; i++) value = 2 * value + (coin() ? 0 : 1);
  } while (value >= 10);
  return ['lit', 'num', ['+', value ? Array(value).fill('t') : null, ['t']], ['+', null, ['t']]];
}

const liveLinkTiming = process.argv.includes('--time-link') ? {ms: 0} : undefined;
const vm = new WasmValues(new WebAssembly.Module(readFileSync(wasm)), {pairCells: 4194304, randomSeed: seed, liveLinkTiming});
const counters = ['live_aot_hits', 'live_linked_hits', 'live_open_calls', 'live_direct_calls', 'live_recompiles', 'live_code_cache_hits',
  'region_enters', 'region_calls', 'region_returns', 'region_edges', 'region_frames'];
function sample(name, expected) {
  const input = vm.encode(name);
  const heap = vm.exports;
  const live = heap.stat_live_cells(), reclaimed = heap.stat_reclaimed_cells();
  const tracked = counters.filter(key => heap[key]);
  const before = tracked.map(key => heap[key].value);
  const previousLinkMs = liveLinkTiming?.ms;
  const start = performance.now();
  const result = vm.choose(input);
  const ms = performance.now() - start;
  const pairs = heap.stat_live_cells() - live + ((heap.stat_reclaimed_cells() - reclaimed) >>> 0);
  assert.deepEqual(vm.decode(result), expected);
  const compiled = Object.fromEntries(tracked.map((key, i) => [key, (heap[key].value - before[i]) >>> 0]));
  if (liveLinkTiming) compiled.hostLinkMs = liveLinkTiming.ms - previousLinkMs;
  return {name, ms, pairs, ...compiled};
}

try {
  const initialization = sample('init', null);
  const samples = [];
  if (first) {
    const expected = first === 'character' ? {char: 'A'} : Array.from({length: 10}, digit);
    samples.push(sample(first, expected), sample('coin', coin()));
  } else {
    for (let trial = 0; trial < 3; trial++) {
      samples.push(sample('call', 'b'), sample('character', {char: 'A'}),
        sample('digits', Array.from({length: 10}, digit)), sample('coin', coin()));
    }
  }
  console.log(JSON.stringify({seed: seed.toString(), initialization, samples}, null, 2));
} finally {
  vm.destroy();
}
