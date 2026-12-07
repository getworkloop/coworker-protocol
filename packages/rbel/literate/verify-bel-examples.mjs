// Run the portable compiler's ordinary example selectors in one Wasm instance.
import {readFileSync, writeSync} from 'node:fs';
import {createInterface} from 'node:readline';
import {WasmValues} from './wasm-values.mjs';

const [binary, start, count, stride = "1", seed] = process.argv.slice(2);
const queued = start === '--queue';
const module = new WebAssembly.Module(readFileSync(binary));
const driver = new WasmValues(module, {
  pairCells: 4194304,
  randomSeed: seed === undefined ? undefined : BigInt(seed),
});
try {
  // Prepare and root the arguments before any example can raise a Bel error.
  const requests = Array.from({length: Number(count)}, (_, index) => {
    const selector = queued ? index : Number(start) + index * Number(stride);
    const args = driver.encode([`mod-example-${selector}`]);
    driver.retain(args);
    return args;
  });
  function run(args) {
    let outcome;
    try {
      const answer = driver.allocate('choose_args', args);
      outcome = driver.decode(answer) === 't' ? null : false;
    } catch (error) {
      outcome = error.message;
    }
    writeSync(1, JSON.stringify(outcome) + '\n');
  }
  if (queued) {
    for await (const line of createInterface({input: process.stdin})) {
      const index = Number(line);
      if (!Number.isInteger(index) || index < 0 || index >= requests.length) throw Error('invalid selector index');
      run(requests[index]);
    }
  } else {
    for (const args of requests) run(args);
  }
} finally {
  driver.destroy();
}
