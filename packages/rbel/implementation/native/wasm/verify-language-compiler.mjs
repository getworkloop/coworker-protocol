// Black-box behavior and resource evidence for source-compiled ABI2 fixtures.
import {readFileSync, writeFileSync} from 'node:fs';
import {resolve, join} from 'node:path';
import assert from 'node:assert/strict';
import {WasmValues} from '../../../literate/wasm-values.mjs';
const directory = resolve(process.argv[2]);
const create = (name, configuration = {}) => new WasmValues(
  new WebAssembly.Module(readFileSync(join(directory, name + '.wasm'))),
  {pairCells:4096, rootSlots:4096, hostSlots:256, symbolSlots:256, callLimit:32, ...configuration});
const results = [];
const cases = [
  ['identity', ['t'], 't'], ['join-roots', [null], [['left'], 'right']],
  ['closure', [null], ['left', 'right']], ['all-rest', ['a', 'b'], ['a', 'b']],
  ['dotted-rest', ['a', 'b', 'c'], ['b', 'c']], ['apply', [null], {pair:['a', 'b']}],
  ['mutate', [null], {pair:['a', 'b']}],
  ['primitive-shadow', [null], {pair:['a', 'b']}],
  ['primitive-shadow-car', [null], {pair:['a', 'b']}], ['let-shadow', [null], 'outer'],
  ['do-empty', [null], null], ['multi-body', [null], 'value'],
  ['catch-payload', [null], ['oops']], ['catch-type', [null], 'type-error'],
  ['catch-recovery-error', [null], 'outer'], ['catch-arity', [null], 'arity-error'],
  ['catch-apply-tail', [null], 'invalid-argument-list'], ['catch-noncallable', [null], 'not-callable'],
  ['self-tail-swap', [['t'], 'left', 'right', [null]], {pair:['right', 'left']}],
  ['self-tail-shadow', ['t'], 'shadowed'], ['self-tail-rest', ['t'], ['a', 'b']],
  ['self-tail-mutated-callee', [[null]], ['t']],
  ['scan-mutation', [[['a'], ['b']]], 'type-error'],
  ['scan-fresh-result', [['t']], null],
  ['fixed-mutated-callee', [[null]], {pair:[['once'], 'right']}],
];
for (const [name, argumentsValue, expected] of cases) {
  const values = create(name);
  try {
    assert.deepEqual(values.decode(values.allocate('choose_args', values.encode(argumentsValue))), expected);
    assert.equal(values.exports.stat_root_top(), 0);
    results.push({name, passed:true});
  } finally { values.destroy(); }
}
{
  const values = create('scan-churn', {pairCells:2048});
  try {
    const args = values.encode([Array(1100).fill(null)]);
    const before = values.exports.stat_collections();
    assert.equal(values.decode(values.allocate('choose_args', args)), 't');
    assert.ok(values.exports.stat_collections() > before);
    results.push({name:'scan-survives-reused-pair-addresses', passed:true});
  } finally { values.destroy(); }
}
{
  // A host can explicitly reproduce a run, including with seed zero.
  const values = create('coin', {randomSeed:0n});
  try {
    const expected = [1, 0, 0, 1, 0, 0, 0, 1];
    const toss = () => values.allocate('choose_args', 0);
    assert.deepEqual(expected.map(toss), expected);
    values.exports.random_seed(0n);
    assert.deepEqual(expected.map(toss), expected);
    const module = new WebAssembly.Module(readFileSync(join(directory, 'coin.wasm')));
    const raw = new WebAssembly.Instance(module).exports;
    assert.equal(raw.runtime_init(4096,4096,256,256,32), 0);
    raw.choose_args(0);
    assert.notEqual(raw.completion_status(), 0);
    raw.random_seed(0n);
    assert.equal(raw.choose_args(0), 1);
    assert.equal(raw.completion_status(), 0);
    results.push({name:'coin-seeding-and-recovery', passed:true});
  } finally { values.destroy(); }
}
{
  const values = create('let-expiry', {pairCells:1024});
  try {
    let xs = 0;
    for (let i = 0; i < 300; i++) xs = values.allocate('join', 1, xs);
    assert.deepEqual(values.decode(values.allocate('choose', xs)), {pair:['t','t']});
    assert(values.exports.stat_collections() > 0);
    assert.equal(values.exports.stat_root_top(), 0);
    results.push({name:'non-tail-let-releases-expired-bindings-before-next-operand', passed:true});
  } finally { values.destroy(); }
}
{
  // The second copy must release its consumed prefix as it builds the result.
  const values = create('self-tail-consumed-input', {pairCells:1024});
  try {
    const input = Array.from({length:340}, (_, i) => i % 2 ? {char:'a'} : null);
    assert.deepEqual(values.decode(values.allocate('choose', values.encode(input))), input);
    assert(values.exports.stat_collections() > 0);
    results.push({name:'self-tail-releases-consumed-input', passed:true});
  } finally { values.destroy(); }
}
{
  const values = create('spread-rest', {pairCells:1024});
  try {
    const suffix = values.encode({pair:['end', 'tail']});
    const suffixRoot = values.retain(suffix);
    let argumentsList = values.allocate('join', suffix, 0);
    for (let i = 0; i < 200; i++) argumentsList = values.allocate('join', i % 2, argumentsList);
    const argumentsRoot = values.retain(argumentsList);
    try {
      values.exports.collect();
      while (values.exports.stat_live_cells() < 1010) values.allocate('join', 0, 0);
      const before = values.exports.stat_collections();
      let output = values.allocate('choose', argumentsList);
      assert(values.exports.stat_collections() > before);
      const memory = new DataView(values.exports.memory.buffer);
      for (let i = 199; i >= 0; i--) {
        assert.equal(memory.getInt32(output, true), i % 2);
        output = memory.getInt32(output + 4, true);
      }
      assert.equal(output, suffix);
      assert.equal(values.exports.stat_root_top(), 0);
      results.push({name:'apply-preserves-prefix-and-dotted-tail-through-collection', passed:true});
    } finally {
      values.release(argumentsRoot);
      values.release(suffixRoot);
    }
  } finally { values.destroy(); }
}
{
  const values = create('error-reuse');
  try {
    for (let i = 0; i < 1000; i++) {
      assert.throws(() => values.allocate('choose_args', values.encode(['t'])), error => {
        assert.equal(error.rbel?.payload, 'failed');
        const id = error.rbel.function, e = values.exports;
        const text = (address, length) => new TextDecoder('utf-8', {fatal:true})
          .decode(new Uint8Array(e.memory.buffer, address, length));
        assert.equal(text(e.diag_source_addr(id), e.diag_source_len(id)), '<ast>');
        assert.equal(text(e.diag_function_addr(id), e.diag_function_len(id)), 'test');
        assert.equal(e.diag_line(id), 0);
        return true;
      });
      assert.equal(values.decode(values.allocate('choose_args', values.encode([null]))), 'recovered');
      assert.equal(values.exports.stat_root_top(), 0);
    }
    results.push({name:'repeated-error-reuse-and-source-diagnostics', passed:true});
  } finally { values.destroy(); }
}
{
  const values = create('nested-error-origin');
  try {
    assert.throws(() => values.allocate('choose_args', values.encode(['nested'])), error => {
      assert.equal(error.rbel.payload, 'nested');
      assert.equal(error.rbel.name, 'other-test');
      assert.equal(error.rbel.source, '<ast>');
      return true;
    });
    results.push({name:'nested-lambda-reports-its-defining-function', passed:true});
  } finally { values.destroy(); }
}
{
  const values = create('non-tail-bound');
  try {
    assert.equal(values.decode(values.allocate('choose_args', values.encode(['t']))), 'call-depth-exhausted');
    assert.equal(values.decode(values.allocate('choose_args', values.encode([null]))), 'recovered');
    assert.equal(values.exports.stat_root_top(), 0);
    assert.equal(values.exports.stat_max_calls(), 32);
    results.push({name:'non-tail-bound-is-recoverable', passed:true});
  } finally { values.destroy(); }
}
{
  const values = create('non-tail-bound', {rootSlots:32768, callLimit:512});
  try {
    assert.equal(values.decode(values.allocate('choose_args', values.encode(['t']))), 'call-depth-exhausted');
    assert.equal(values.decode(values.allocate('choose_args', values.encode([null]))), 'recovered');
    assert.equal(values.exports.stat_root_top(), 0);
    assert.equal(values.exports.stat_max_calls(), 512);
    results.push({name:'maximum-accepted-call-limit-is-recoverable', passed:true});
  } finally { values.destroy(); }
}
{
  const values = create('intermediate-gc');
  try {
    let list = 0;
    for (let i = 0; i < 600; i++) list = values.allocate('join', 0, list);
    assert.deepEqual(values.decode(values.allocate('choose', list)), [['left'], 'right']);
    assert(values.exports.stat_collections() > 0);
    assert(values.exports.stat_reclaimed_cells() > 0);
    assert.equal(values.exports.stat_root_top(), 0);
    results.push({name:'earlier-sibling-survives-later-allocation-and-collection', passed:true,
      collections:values.exports.stat_collections()});
  } finally { values.destroy(); }
}
{
  const values = create('escaping-capture');
  try {
    const closure = values.allocate('choose_args', values.encode(['captured']));
    const root = values.retain(closure);
    try {
      for (let i = 0; i < 20000; i++) values.allocate('join', 0, 0);
      assert.deepEqual(values.decode(values.allocate('invoke_value', closure, values.encode([['tail']]))), ['captured', 'tail']);
      assert(values.exports.stat_collections() > 0);
      assert.equal(values.exports.stat_root_top(), 0);
      results.push({name:'escaping-capture-survives-host-retention-and-collections', passed:true});
    } finally { values.release(root); }
  } finally { values.destroy(); }
}
{
  const values = create('do-discard-handoff', {pairCells:1024});
  try {
    const args = [Array(300).fill(null), ...Array(63).fill(null)];
    const closure = values.allocate('choose_args', values.encode(args));
    const retained = values.retain(closure);
    try {
      assert.equal(values.exports.collect(), 0);
      assert.equal(values.allocate('invoke_value', closure, 0), 0);
      assert.equal(values.exports.stat_root_top(), 0);
      results.push({name:'do-discard-releases-output-handoff-before-capturing-environment', passed:true});
    } finally { values.release(retained); }
  } finally { values.destroy(); }
}
{
  for (const rootSlots of [16, 32, 64, 65]) {
    const values = create('wide-entry', {rootSlots});
    try {
      assert.equal(values.exports.choose(...Array(64).fill(0)), 0);
      assert.equal(values.exports.completion_status(), 2);
      assert.equal(values.decode(values.exports.error_value()), 'root-exhausted');
      assert.equal(values.exports.stat_root_top(), 0);
      const args = values.encode(Array(64).fill(null));
      assert.equal(values.exports.choose_args(args), 0);
      assert.equal(values.exports.completion_status(), 2);
      assert.equal(values.decode(values.exports.error_value()), 'root-exhausted');
      assert.equal(values.exports.stat_root_top(), 0);
      assert.deepEqual(values.decode(values.allocate('join', 0, 0)), [null]);
    } finally { values.destroy(); }
  }
  const values = create('wide-entry', {rootSlots:256});
  try {
    assert.equal(values.allocate('choose', ...Array(64).fill(0)), 0);
    assert.equal(values.exports.stat_root_top(), 0);
  } finally { values.destroy(); }
  results.push({name:'public-positional-and-generic-root-exhaustion-publish-THROW-and-nil', passed:true});
}
for (const name of ['direct-tail', 'mutual-tail', 'closure-tail', 'apply-tail']) {
  const values = create(name, {pairCells:1200000, callLimit:8});
  try {
    let list = 0;
    for (let i = 0; i < 1000000; i++) list = values.allocate('join', 0, list);
    const e = values.exports;
    const args = values.allocate('join', list, 0);
    const before = e.stat_live_cells() + e.stat_reclaimed_cells();
    assert.equal(values.allocate('choose_args', args), 1);
    assert.equal(e.stat_root_top(), 0);
    assert(e.stat_max_calls() <= 3);
    assert(e.stat_tail_transfers() >= 1000000);
    if (name === 'direct-tail' || name === 'mutual-tail') {
      assert.equal(e.stat_live_cells() + e.stat_reclaimed_cells() - before, 0,
        'a statically known fixed-arity tail walk should allocate zero pairs');
    } else {
      assert(e.stat_collections() > 0);
    }
    results.push({name:'million-step-' + name, passed:true, maximum_calls:e.stat_max_calls(),
      maximum_roots:e.stat_max_roots(), tail_transfers:e.stat_tail_transfers(), collections:e.stat_collections()});
  } finally { values.destroy(); }
}
for (const result of results) console.log('PASS ' + result.name);
writeFileSync(join(directory, 'wasm-results.json'), JSON.stringify(results, null, 2) + '\n');
