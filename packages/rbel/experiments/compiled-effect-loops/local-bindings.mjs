import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { WasmValues } from "../../literate/wasm-values.mjs";

const [baseline, candidate] = process.argv.slice(2).map((path) =>
  new WebAssembly.Module(readFileSync(path))
);
const ratio = (n) => [n < 0 ? "-" : "+", Array(Math.abs(n)).fill("t"), ["t"]];
const probes = [
  ["parallel", null, ["changed", "b", "changed"]],
  ["sequential", null, ["a", "b", "changed"]],
  ["shadow", null, "shadowed"],
  ["entry-shadow", null, "no-entry"],
  ["entry-shadow", "runtime-binding", "has-entry"],
  ["rebind", ["a", "b", "c"], ["a", "b", "c"]],
  ["external-edit", ["initial"], ["changed"]],
  ["escape", null],
  ["head", null, null],
  ["rotate", ["only-one"]],
  ["rotate", ["a", "b", "c", "extra"]],
  ["rotate", { pair: ["a", "tail"] }],
  ["sample-power", null, ["lit", "num", ratio(-46), ratio(9)]],
  ["alt-power", null, ["lit", "num", ratio(-11), ratio(-2)]],
  ["number-sharing", null],
  ["number-mutation", null],
  ["rebind-product", null],
  ["rebind-simplify", null],
];

function graph(vm, roots) {
  const edges = [],
    seen = new Map(),
    memory = new DataView(vm.exports.memory.buffer);
  function visit(raw) {
    if (!vm.pairp(raw)) return { atom: vm.decode(raw) };
    if (seen.has(raw)) return { pair: seen.get(raw) };
    const id = edges.length;
    seen.set(raw, id);
    edges.push(null);
    edges[id] = [
      visit(memory.getInt32(raw, true)),
      visit(memory.getInt32(raw + 4, true)),
    ];
    return { pair: id };
  }
  return { roots: roots.map(visit), edges };
}
function withVm(module, config, action) {
  const vm = new WasmValues(module, {
    pairCells: 4194304,
    randomSeed: 0n,
    ...config,
  });
  try {
    vm.choose(vm.encode("init"));
    return action(vm);
  } finally {
    vm.destroy();
  }
}
function call(vm, name, input) {
  const args = vm.list(vm.allocate("join", vm.encode(name), input));
  return vm.withRoots([args], () => {
    const result = vm.exports.choose_args(args);
    vm.checkCompletion();
    return result;
  });
}
const hits = (vm) => vm.exports.region_binding_plans?.value ?? 0;
function rotate(module, rootSlots, optimized) {
  return withVm(module, { rootSlots }, (vm) => {
    for (const label of ["first-live-value", "second-live-value"]) {
      const shared = vm.encode([label]);
      vm.withRoots([shared], () => {
        const other = vm.encode(["other", label]);
        const payload = vm.list(shared, other, shared);
        vm.withRoots([payload], () => {
          const before = hits(vm), first = call(vm, "rotate", payload);
          vm.withRoots([first], () => {
            const next = call(vm, "rotate", payload);
            assert.notEqual(
              first,
              next,
              "each invocation returns a fresh list",
            );
            assert.deepEqual(vm.fields(first), [other, shared, shared]);
            assert.deepEqual(vm.fields(next), [other, shared, shared]);
            assert.equal(hits(vm) - before, optimized ? 2 : 0);
          });
        });
      });
      vm.exports.collect();
    }
  });
}
function probe(module, [op, value, expected]) {
  return withVm(module, {}, (vm) => {
    const payload = vm.encode(value);
    return vm.withRoots([payload], () => {
      let raw;
      try {
        raw = call(vm, op, payload);
      } catch (error) {
        assert.ok(error.rbel, op);
        const { status, kind, payload } = error.rbel;
        return { error: { status, kind, payload }, hits: hits(vm) };
      }
      return vm.withRoots([raw], () => {
        if (expected !== undefined) {
          assert.deepEqual(vm.decode(raw), expected, op);
        }
        return { graph: graph(vm, [payload, raw]), hits: hits(vm) };
      });
    });
  });
}
for (const test of probes) {
  const before = probe(baseline, test), after = probe(candidate, test);
  assert.deepEqual(after.error, before.error, test[0]);
  assert.deepEqual(after.graph, before.graph, test[0]);
  if (test[2] !== undefined) assert.ok(!after.error, test[0]);
  if (["parallel", "sequential", "head"].includes(test[0])) {
    assert.equal(after.hits, 1, test[0]);
  }
  if (test[0] === "rotate") {
    assert.ok(before.error, "malformed required arguments must fail");
    assert.equal(after.hits, 0);
  }
  if (["shadow", "rebind", "external-edit", "escape"].includes(test[0])) {
    assert.equal(after.hits, 0, test[0]);
  }
}
for (const rootSlots of [262144, 32768]) {
  rotate(baseline, rootSlots, false);
  rotate(candidate, rootSlots, rootSlots === 262144);
}
console.log(
  "Passed result, error, pair identity, runtime input, collection and resource comparisons.",
);
