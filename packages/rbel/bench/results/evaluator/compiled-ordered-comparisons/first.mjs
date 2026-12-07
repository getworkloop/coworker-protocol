import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [pkg, file, name] = process.argv.slice(2);
const { WasmValues } = await import(pathToFileURL(resolve(pkg, "literate/wasm-values.mjs")));
const module = new WebAssembly.Module(readFileSync(file));
const vm = new WasmValues(module, { pairCells: 4194304, randomSeed: 0n });
const h = vm.exports;
const ratio = n => [n < 0 ? "-" : "+", n ? Array(Math.abs(n)).fill("t") : null, ["t"]];
const number = (real, imag = 0) => ["lit", "num", ratio(real), ratio(imag)];
const printed = Array.from("what he said", char => ({ char }));
const expected = {
  prs: printed,
  record: printed,
  range: "t",
  reader: ["fn", ["_"], ["cons", "_", ["quote", "b"]]],
  fraction: number(1),
  swap: ["b", "c", "a"],
  power: number(-46, 9),
};
function verify(raw, value) {
  vm.checkCompletion();
  vm.withRoots([raw], () => {
    const decoded = vm.decodeRooted(raw, 0, { nodes: 0 }, true);
    assert.deepEqual(decoded, value);
  });
}
try {
  vm.choose(vm.encode("init"));
  const args = vm.list(vm.encode(name === "range" ? number(10) : "sample"));
  vm.withRoots([args], () => {
    const steps = h.region_trial_steps.value;
    const live = h.stat_live_cells(), reclaimed = h.stat_reclaimed_cells();
    const start = performance.now();
    const result = h.choose_args(args);
    const firstMs = performance.now() - start;
    const trialSteps = h.region_trial_steps.value - steps;
    const pairs = h.stat_live_cells() - live + ((h.stat_reclaimed_cells() - reclaimed) >>> 0);
    verify(result, expected[name]);
    verify(h.choose_args(args), name === "reader" ? null : expected[name]);
    console.log(JSON.stringify({ firstMs, trialSteps, pairs }));
  });
} finally {
  vm.destroy();
}
