// Compare an aliased repetition macro and user-supplied count with ordinary Bel.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const [pkg, stock, compiled] = process.argv.slice(2);
const { WasmValues } = await import(
  pathToFileURL(resolve(pkg, "literate/wasm-values.mjs"))
);
const modules = [stock, compiled].map((f) =>
  new WebAssembly.Module(readFileSync(f))
);
function run(module, op, seed, settings) {
  let vm, phase = "init";
  try {
    vm = new WasmValues(module, {
      pairCells: 4194304,
      randomSeed: BigInt(seed),
      ...settings,
    });
    const call = (k) => vm.choose(vm.encode(k)), h = vm.exports;
    call("init");
    phase = op;
    const metric = (key) => h["region_compiled_" + key]?.value ?? 0;
    const before = metric("collectors"), start = performance.now();
    const result = call(op),
      ms = performance.now() - start,
      value = vm.decode(result);
    const loops = metric("collectors") - before;
    phase = "following";
    const following = Array.from({ length: 8 }, () => vm.decode(call("coin")));
    return { outcome: { value, following }, loops, ms };
  } catch (e) {
    const err = e.rbel;
    return {
      outcome: {
        phase,
        error: err
          ? {
            status: err.status,
            kind: err.kind,
            site: err.site,
            name: err.name,
            payload: err.payload,
          }
          : e.message,
      },
      loops: 0,
    };
  } finally {
    vm?.destroy();
  }
}
const rows = [];
for (
  const [op, seed, settings] of [
    ...[0, 57].flatMap((seed) =>
      ["empty", "one", "seven", "limit", "beyond", "shared", "edit"].map(
        (op) => [op, seed, {}],
      )
    ),
    ...[{ rootSlots: 32768 }, { callLimit: 256 }, { pairCells: 262144 }].map(
      (s) => ["seven", 57, s],
    ),
  ]
) {
  const [ref, actual] = modules.map((m) => run(m, op, seed, settings));
  assert.deepEqual(actual.outcome, ref.outcome, op + " " + seed);
  if (
    !Object.keys(settings).length &&
    ["empty", "one", "seven", "limit"].includes(op)
  ) {
    assert.equal(actual.loops, 1, op + " " + seed);
  } else if (["beyond", "edit"].includes(op) || Object.keys(settings).length) {
    assert.equal(actual.loops, 0, op + " " + seed);
  }
  rows.push({
    op,
    seed,
    settings,
    loops: actual.loops,
    stockMs: ref.ms,
    compiledMs: actual.ms,
  });
}
console.log(JSON.stringify(rows, null, 2));
