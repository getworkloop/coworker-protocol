import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [pkg, file, workload] = process.argv.slice(2);
const { WasmValues } = await import(
  pathToFileURL(resolve(pkg, "literate/wasm-values.mjs"))
);
const bytes = readFileSync(file);
const start = performance.now();
const module = new WebAssembly.Module(bytes);
const compiled = performance.now();
const vm = new WasmValues(module, { pairCells: 4194304, randomSeed: 0n });
const instantiated = performance.now();
const h = vm.exports;
const cells = () =>
  (h.stat_live_cells() >>> 0) + (h.stat_reclaimed_cells() >>> 0);
const ratio = (n) => [n < 0 ? "-" : "+", Array(Math.abs(n)).fill("t"), ["t"]];
function keep(value) {
  vm.retain(value);
  return value;
}

try {
  vm.choose(vm.encode("init"));
  const initialized = performance.now();
  let args, check;
  if (workload === "live") {
    const shared = keep(vm.encode(["runtime-value"]));
    const middle = keep(vm.encode(["second-runtime-value"]));
    const payload = keep(vm.list(shared, middle, shared));
    const request = vm.allocate("join", vm.encode("rotate"), payload);
    args = keep(vm.list(request));
    check = (value) =>
      assert.deepEqual(vm.fields(value), [middle, shared, shared]);
  } else {
    assert.ok(workload === "swap" || workload === "power");
    const expected = workload === "swap"
      ? ["b", "c", "a"]
      : ["lit", "num", ratio(-46), ratio(9)];
    args = keep(vm.list(vm.encode("sample")));
    check = (value) => assert.deepEqual(vm.decode(value), expected);
  }
  const allocated = cells();
  const before = performance.now();
  const result = h.choose_args(args);
  const first = performance.now() - before;
  const allocatedPairs = cells() - allocated;
  vm.checkCompletion();
  check(result);
  console.log(JSON.stringify({
    moduleMs: compiled - start,
    instanceMs: instantiated - compiled,
    initMs: initialized - instantiated,
    first,
    allocatedPairs,
    bindingPlans: h.region_binding_plans?.value ?? 0,
  }));
} finally {
  vm.destroy();
}
