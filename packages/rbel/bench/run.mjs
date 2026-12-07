import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync} from 'node:fs';
import {cpus, release} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {WasmValues} from '../literate/wasm-values.mjs';

const root = fileURLToPath(new URL('../', import.meta.url));
const literate = join(root, 'literate');
const install = join(root, 'target/rbel-wasm-bootstrap');
const tools = join(install, 'libexec/rbel');
const output = join(root, 'target/bench');
const heap = {pairCells: 4194304, randomSeed: 0n};
const chars = text => Array.from(text, char => ({char}));
const reversed = chars('elba');

const workloads = [
  {name: 'rev-direct', source: 'bench-rev.rbel', input: chars('able'), expected: reversed,
    trials: 5, warmups: 4, batches: 5, calls: 32},
  {name: 'rev-pg-evaluator', source: 'bel-evaluator.rbel', input: ['rev', chars('able')], expected: reversed,
    trials: 3, warmups: 0, batches: 1, calls: 1},
  {name: 'file-load', source: 'bench-file-load.rbel', input: 'load', expected: null, first: 'prepare',
    trials: 1, warmups: 0, batches: 1, calls: 1},
];

function hash(data) {
  return createHash('sha256').update(data).digest('hex');
}

// Every successful pair allocation increments live cells. A collection moves dead
// cells from live to reclaimed. Count reclaimed cells in 64 bits in the measured
// module because a single Bel load can wrap the runtime's 32-bit counter.
function countReclaimed(wat) {
  const update = '(global.set $reclaimed (i32.add (global.get $reclaimed) (local.get $dead)))';
  assert.ok(wat.startsWith('(module') && wat.includes(update) && wat.indexOf(update) === wat.lastIndexOf(update),
    'expected one reclaimed-cell update in the emitted Wasm runtime');
  return wat.replace('(module', '(module (global $bench_reclaimed (export "bench_reclaimed") (mut i64) (i64.const 0))')
    .replace(update, update + '\n (global.set $bench_reclaimed (i64.add (global.get $bench_reclaimed) (i64.extend_i32_u (local.get $dead))))');
}

function allocated(vm) {
  const wide = vm.exports.bench_reclaimed.value;
  assert.equal(Number(BigInt.asUintN(32, wide)), vm.exports.stat_reclaimed_cells() >>> 0);
  return wide + BigInt(vm.exports.stat_live_cells() >>> 0);
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

function medians(rows) {
  return Object.fromEntries(Object.keys(rows[0]).map(key => [key, median(rows.map(r => r[key]))]));
}

function compile(source, work) {
  const wat = join(work, 'program.wat');
  const wasm = join(work, 'program.wasm');
  const start = performance.now();
  execFileSync(join(install, 'bin/rbel'), ['emit', join(literate, source), '-o', wat], {stdio: 'inherit'});
  const emitMs = performance.now() - start;
  const original = readFileSync(wat, 'utf8');
  writeFileSync(wat, countReclaimed(original));
  const assembling = performance.now();
  execFileSync(join(tools, 'wat2wasm'), [wat, '-o', wasm], {stdio: 'inherit'});
  const assembleMs = performance.now() - assembling;
  return {bytes: readFileSync(wasm), watSha256: hash(original), emitMs, assembleMs};
}

function measureCalls(vm, workload, argument) {
  for (let i = 0; i < workload.warmups; i++) {
    assert.deepEqual(vm.decode(vm.choose(argument)), workload.expected);
  }
  const batches = [];
  for (let batch = 0; batch < workload.batches; batch++) {
    const before = allocated(vm);
    const start = performance.now();
    let answer;
    for (let i = 0; i < workload.calls; i++) answer = vm.choose(argument);
    const elapsed = performance.now() - start;
    const pairs = Number(allocated(vm) - before);
    assert.ok(Number.isSafeInteger(pairs) && pairs >= 0);
    assert.deepEqual(vm.decode(answer), workload.expected);
    batches.push({callMs: elapsed / workload.calls, pairsPerCall: pairs / workload.calls});
  }
  return medians(batches);
}

function benchmark(workload, work) {
  const {name, source, trials, warmups, batches, calls} = workload;
  const samples = [];
  let watSha256;
  for (let trial = 1; trial <= trials; trial++) {
    console.log(`${name}  trial ${trial}/${trials}`);
    const build = compile(source, work);
    watSha256 ??= build.watSha256;
    assert.equal(build.watSha256, watSha256, 'compiler output changed between trials');
    const start = performance.now();
    const vm = new WasmValues(new WebAssembly.Module(build.bytes), heap);
    try {
      const first = vm.choose(vm.encode(workload.first ?? workload.input));
      const firstResultMs = performance.now() - start;
      assert.deepEqual(vm.decode(first), workload.expected);
      const arg = vm.encode(workload.input);
      const call = vm.withRoots([arg], () => measureCalls(vm, workload, arg));
      if (name === 'file-load') {
        assert.deepEqual(vm.decode(vm.choose(vm.encode('verify'))), {pair: ['a', 'b']});
      }
      samples.push({emitMs: build.emitMs, assembleMs: build.assembleMs, firstResultMs, ...call});
    } finally {
      vm.destroy();
    }
  }
  const summary = medians(samples);
  console.log(`  ${summary.callMs.toFixed(2)} ms/call, ${summary.pairsPerCall} pairs/call`);
  return {name, source, watSha256, trials, warmups, batches, callsPerBatch: calls, median: summary, samples};
}

mkdirSync(output, {recursive: true});
const work = mkdtempSync(join(output, 'run-'));
try {
  const report = {
    measuredAt: new Date().toISOString(),
    host: {platform: process.platform, release: release(), arch: process.arch, cpu: cpus()[0]?.model,
      node: process.version, v8: process.versions.v8},
    compilerSha256: hash(readFileSync(join(tools, 'core.wasm'))),
    assemblerSha256: hash(readFileSync(join(tools, 'wat2wasm'))),
    chapterSha256: hash(readFileSync(join(literate, 'bel.rbel.md'))),
    pairCells: heap.pairCells,
    benchmarks: workloads.map(workload => benchmark(workload, work)),
  };
  const latest = join(output, 'latest.json');
  writeFileSync(join(work, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  renameSync(join(work, 'report.json'), latest);
  console.log(`Results saved to ${latest}`);
} finally {
  rmSync(work, {recursive: true, force: true});
}
