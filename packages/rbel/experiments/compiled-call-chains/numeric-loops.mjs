import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { WasmValues } from '../../literate/wasm-values.mjs';

const inputs = process.argv.slice(2);
assert.equal(inputs.length, 2, 'pass a reference and candidate Wasm module');
const modules = inputs.map((f) => new WebAssembly.Module(readFileSync(f)));
function vm(module, options = {}) {
  const machine = new WasmValues(module, { pairCells: 4194304, randomSeed: 42n, ...options });
  try {
    machine.choose(machine.encode('init'));
    return machine;
  } catch (e) {
    machine.destroy();
    throw e;
  }
}
const num = (
  n,
  d = 1,
) => ['lit', 'num', [
  n < 0 ? '-' : '+',
  n ? Array(Math.abs(n)).fill('t') : null,
  Array(d).fill('t'),
], ['+', null, ['t']]];
// Every globally reachable pair has a stable label in this identical source
// program. A returned number can share a real input or library cell, and
// two equal results can have different freshly allocated cells.
function globalLabels(v) {
  const h = v.exports, mem = new DataView(h.memory.buffer);
  const labels = new Map(), pending = [v.choose(v.encode('world'))];
  while (pending.length) {
    const x = pending.pop();
    if (!h.pair_valid(x) || labels.has(x)) continue;
    labels.set(x, labels.size);
    pending.push(mem.getInt32(x + 4, true), mem.getInt32(x, true));
  }
  return labels;
}
function graph(v, roots, known) {
  const h = v.exports, mem = new DataView(h.memory.buffer), seen = new Map(), edges = [];
  function visit(x) {
    if (!h.pair_valid(x)) return ['atom', v.decode(x)];
    if (known.has(x)) return ['global', known.get(x)];
    if (seen.has(x)) return ['pair', seen.get(x)];
    const i = edges.length;
    seen.set(x, i);
    edges.push(null);
    edges[i] = [visit(mem.getInt32(x, true)), visit(mem.getInt32(x + 4, true))];
    return ['pair', i];
  }
  return { roots: roots.map(visit), edges };
}
function error(e) {
  if (e.rbel) return { error: e.rbel.payload, status: e.rbel.status, kind: e.rbel.kind };
  if (/^rbel initialization failed \(status \d+\)$/.test(e.message)) {
    return { initialization: e.message };
  }
  throw e;
}
function sample(v, op, labels) {
  const input = v.encode(op);
  try {
    return v.withRoots([input], () => graph(v, [input, v.choose(input)], labels));
  } catch (e) {
    return error(e);
  }
}
const machines = modules.map((m) => vm(m));
let n = 0;
try {
  const known = machines.map(globalLabels);
  assert.equal(known[0].size, known[1].size, 'global graphs');
  const cases = [
    [0, 0],
    [0, 1],
    [1, 0],
    [1, 1],
    [2, 1],
    [2, 2],
    [3, 2],
    [7, 3],
    [0, 7],
    [9, 9],
    [65, 1],
    [127, 1],
    [128, 1],
    [129, 1],
    [-2, 1],
  ];
  for (const op of ['add', 'sub', 'mul', 'eq', 'lt', 'gt', 'pint']) {
    for (const [a, b] of cases) {
      const request = [op, num(a), num(b)];
      const ref = sample(machines[0], request, known[0]);
      const res = sample(machines[1], request, known[1]);
      assert.deepEqual(res, ref, op + ' ' + a + ' ' + b);
      n++;
    }
    const request = [op, num(1, 2), num(3, 2)];
    assert.deepEqual(
      sample(machines[1], request, known[1]),
      sample(machines[0], request, known[0]),
      op + ' fractions',
    );
    n++;
  }
  // probe-two returns both arguments, i1 and two independently computed
  // results. Compare every pair edge, including aliases into inputs or globals.
  const fractions = [
    [num(1, 20), num(19, 20)], [num(19), num(20)],
    [num(0), num(1, 2)], [num(1, 4), num(1, 2)], [num(2, 4), num(4, 6)],
    [num(7, 8), num(4, 3)], [num(31, 32), num(1, 2)],
    [num(1, 3), num(1, 33)], [num(-1, 2), num(1, 3)],
    [num(1, 2), num(-1, 3)], [num(1), num(0)],
    [['lit', 'num', num(2)[2], num(1, 2)[2]], num(1, 2)],
    [['lit', 'num', ['+', ['q'], ['t']], num(0)[2]], num(1, 2)],
  ];
  for (const op of ['add', 'div']) {
    for (const [left, right] of fractions) {
      const request = [op, left, right];
      const ref = sample(machines[0], request, known[0]);
      const actual = sample(machines[1], request, known[1]);
      assert.deepEqual(actual, ref, JSON.stringify(request));
      n++;
    }
  }
  assert.ok(machines[1].exports.region_hot_arith.value > 0, 'exercised numeric lowering');
} finally {
  machines.forEach((v) => v.destroy());
}
const probes = {
  stride: 't',
  up: ['c', 'd'],
  shadow: ['c', 'd', 'e', 'f'],
  parameter: ['a', 'b', 'c', 'd', 'e', 'f'],
  'edit-operand': ['c', 'd', 'e', 'f'],
  restored: ['e', 'f'],
  'during-body': 'edited',
  'during-binding': 'rebound',
  'edit-helper': num(0),
  'shadow-recip': num(6),
  'edit-recip': num(6),
  'shadow-div': 'shadowed',
  'edit-div': 'rebound',
  outside: ['e', 'f'],
};
const checks = [];
for (const [key, value] of Object.entries(probes)) {
  const observations = modules.map((m) => {
    const v = vm(m);
    try {
      if (key === 'restored') v.choose(v.encode('edit-operand'));
      const h = v.exports, before = h.region_hot_loops?.value ?? 0;
      const out = v.decode(v.choose(v.encode(key)));
      return { out, loops: (h.region_hot_loops?.value ?? 0) - before };
    } finally {
      v.destroy();
    }
  });
  assert.deepEqual(observations[0].out, value, key + ' reference');
  assert.deepEqual(observations[1].out, value, key);
  if (['stride', 'up', 'restored', 'outside'].includes(key)) {
    assert.ok(observations[1].loops, key + ' must use loops');
  }
  if (
    ['shadow', 'parameter', 'edit-operand', 'during-body', 'during-binding', 'edit-helper']
      .includes(key)
  ) assert.equal(observations[1].loops, 0, key + ' must leave compiled loop');
  checks.push({ name: key, loops: observations[1].loops });
}
const quoteNames = [
  'quote',
  'quote-fresh',
  'quote-nested',
  'quote-shadow',
  'virtual-global',
  'virtual-scoped',
];
for (const key of quoteNames) {
  const values = modules.map((m) => {
    const v = vm(m);
    try {
      return v.decode(v.choose(v.encode(key)));
    } finally {
      v.destroy();
    }
  });
  assert.deepEqual(values[1], values[0], key);
  if (key === 'quote-fresh') assert.deepEqual(values[0].slice(0, 2), [null, 't']);
}
const budgets = [
  { rootSlots: 32768 },
  { callLimit: 256 },
  { pairCells: 262144 },
  { rootSlots: 2048, callLimit: 32 },
  { pairCells: 120000, rootSlots: 512, callLimit: 16 },
];
const limited = [];
for (const options of budgets) {
  const results = modules.map((m) => {
    let v;
    try {
      v = vm(m, { hostSlots: 64, symbolSlots: 4096, ...options });
      const before = v.exports.region_hot_loops?.value ?? 0;
      const value = [
        v.decode(v.choose(v.encode('stride'))),
        v.decode(v.choose(v.encode(['div', num(3, 4), num(2)]))),
      ];
      assert.equal((v.exports.region_hot_loops?.value ?? 0) - before, 0);
      return { value };
    } catch (e) {
      return error(e);
    } finally {
      v?.destroy();
    }
  });
  assert.deepEqual(results[1], results[0], JSON.stringify(options));
  limited.push({ options, result: results[0] });
}
console.log(
  JSON.stringify({
    graphComparisons: n,
    checks,
    quasiquoteAndVirtual: quoteNames,
    resourceCases: limited,
  }),
);
