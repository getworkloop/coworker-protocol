// Capture pair identity and macro registrations from an ordinary initialized
// PG library. Symbol numbers and heap addresses are local to each fresh VM.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const { WasmValues } = await import(pathToFileURL(process.argv[3]).href);
const vm = new WasmValues(new WebAssembly.Module(readFileSync(process.argv[2])), {
  pairCells: 4194304,
  randomSeed: 0n,
});
try {
  vm.allocate('choose_args', 0);
  const api = vm.exports, memory = new DataView(api.memory.buffer);
  const car = (x) => memory.getInt32(x, true);
  const cdr = (x) => memory.getInt32(x + 4, true);
  const ctx = api.guest_context(), world = cdr(car(ctx));
  const metadata = car(car(cdr(cdr(cdr(ctx)))));
  const globals = new Map(), owners = new Map(), names = new Map();
  function name(x) {
    if (!names.has(x)) names.set(x, vm.decode(x));
    return names.get(x);
  }
  for (let xs = world; xs; xs = cdr(xs)) {
    const cell = car(xs);
    globals.set(name(car(cell)), cdr(cell));
  }
  for (let xs = metadata; xs; xs = cdr(xs)) {
    const row = car(xs);
    owners.set(car(row), cdr(row));
  }
  const roots = {}, pairs = [], templates = [], symbols = [];
  const seen = new Map(), symbolIds = new Map(), pending = [];
  function intern(text) {
    if (!symbolIds.has(text)) {
      symbolIds.set(text, symbols.length);
      symbols.push(text);
    }
    return symbolIds.get(text);
  }
  function encode(x) {
    if (x === world) return 2147483647;
    if (!x || x % 8 === 2) return x;
    if (x % 8 === 1) return 1 + 8 * intern(name(x));
    if (!api.pair_valid(x)) throw Error('unrecognized reference value');
    if (!seen.has(x)) {
      seen.set(x, pairs.length);
      pairs.push(null);
      pending.push(x);
    }
    return ~seen.get(x);
  }
  for (const key of [...globals.keys()].reverse()) {
    if (key === 'read-world') continue;
    intern(key);
    roots[key] = encode(globals.get(key));
  }
  while (pending.length) {
    const cell = pending.pop(), index = seen.get(cell), a = car(cell), d = cdr(cell);
    pairs[index] = [encode(a), encode(d)];
    if (
      api.pair_valid(d) && a % 8 === 1 && name(a) === 'lit' &&
      car(d) % 8 === 1 && name(car(d)) === 'mac'
    ) {
      templates.push([~index, owners.has(cell) ? encode(owners.get(cell)) : 0]);
    }
  }
  process.stdout.write(JSON.stringify({ symbols, roots, pairs, templates }));
} finally {
  vm.destroy();
}
