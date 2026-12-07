import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { performance } from "node:perf_hooks";
import { WasmValues } from "../../literate/wasm-values.mjs";

const [referencePath, candidatePath, operation, seedArg] = process.argv.slice(
  2,
);
const modules = [referencePath, candidatePath].map((p) =>
  new WebAssembly.Module(readFileSync(p))
);

function measure(module, op, seed, checkIdentity) {
  const vm = new WasmValues(module, {
    pairCells: 4194304,
    randomSeed: BigInt(seed),
  });
  const call = (name) => vm.choose(vm.encode(name));
  const memory = () => new DataView(vm.exports.memory.buffer);
  const field = (x, offset) => memory().getInt32(x + offset, true);
  const count = (key) => vm.exports["region_residual_" + key]?.value ?? 0;
  try {
    call("init");
    const globals = new Map();
    if (checkIdentity) {
      const pending = [call("world")];
      while (pending.length) {
        const x = pending.pop();
        if (!vm.pairp(x) || globals.has(x)) continue;
        globals.set(x, globals.size);
        pending.push(field(x, 4), field(x, 0));
      }
    }
    const input = vm.encode(op);
    const hits = count("calls"), draws = count("coins");
    const start = performance.now(),
      result = vm.choose(input),
      ms = performance.now() - start;
    const calls = count("calls") - hits, coins = count("coins") - draws;
    return vm.withRoots([result], () => {
      const edges = [], seen = new Map();
      function visit(x) {
        if (!vm.pairp(x)) return ["atom", vm.decode(x)];
        if (globals.has(x)) return ["global", globals.get(x)];
        if (seen.has(x)) return ["pair", seen.get(x)];
        const i = edges.length;
        seen.set(x, i);
        edges.push(null);
        edges[i] = [visit(field(x, 0)), visit(field(x, 4))];
        return ["pair", i];
      }
      const root = visit(result), value = vm.decode(result);
      const following = Array.from(
        { length: 8 },
        () => vm.decode(call("next")),
      );
      return { result: { value, root, edges, following }, ms, calls, coins };
    });
  } finally {
    vm.destroy();
  }
}

const ops = [
  "collect",
  "alias",
  "private-edit",
  "interleave",
  "escape",
  "dynamic",
  "replace",
  "callee",
];
const rows = [];
for (const seed of seedArg ? [Number(seedArg)] : [0, 42, 57, 99]) {
  for (const op of operation ? [operation] : ops) {
    const [stock, candidate] = modules.map((m) =>
      measure(m, op, seed, !operation)
    );
    assert.deepEqual(candidate.result, stock.result, op + " seed " + seed);
    if (op === "collect") {
      assert.equal(candidate.calls, 8);
      assert.equal(candidate.coins, 24);
    }
    if (op === "dynamic" || op === "replace" || op === "callee") {
      assert.equal(candidate.calls, 0);
    }
    rows.push({
      op,
      seed,
      referenceMs: stock.ms,
      candidateMs: candidate.ms,
      calls: candidate.calls,
      coins: candidate.coins,
    });
  }
}
function runAfterCollection(module, edit, optimized) {
  const vm = new WasmValues(module, { pairCells: 4194304, randomSeed: 57n });
  const call = (op) => vm.decode(vm.choose(vm.encode(op)));
  const hits = () => vm.exports.region_residual_calls?.value ?? 0;
  try {
    call("init");
    const first = call("collect");
    const collections = vm.exports.stat_collections();
    vm.exports.collect();
    assert.ok(vm.exports.stat_collections() > collections);
    const before = hits(), afterCollection = call("collect");
    if (optimized) assert.equal(hits() - before, 8);
    const replacement = call(edit);
    const beforeEditCall = hits(), afterEdit = call("collect");
    if (optimized) assert.equal(hits() - beforeEditCall, 0);
    const following = Array.from({ length: 8 }, () => call("next"));
    return { first, afterCollection, replacement, afterEdit, following };
  } finally {
    vm.destroy();
  }
}

const edits = operation ? [] : ["callee", "replace"];
for (const edit of edits) {
  const reference = runAfterCollection(modules[0], edit, false);
  const candidate = runAfterCollection(modules[1], edit, true);
  assert.deepEqual(candidate, reference, edit + " after collection");
}
console.log(JSON.stringify({ comparisons: rows.length, editsAfterCollection: edits, rows }, null, 2));
