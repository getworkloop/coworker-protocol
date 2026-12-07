// The guest emits both the original bodies and any replacement instructions.
// The host supplies Wasm module framing and links to this instance's functions.
const i32 = 0x7f;
const header = [0, 97, 115, 109, 1, 0, 0, 0];

function uleb(value) {
  const bytes = [];
  do {
    const next = value >>> 7;
    bytes.push((value & 127) | (next ? 128 : 0));
    value = next;
  } while (value);
  return bytes;
}
function section(id, data) { return [id, ...uleb(data.length), ...data]; }
function name(value) { return [value.length, ...new TextEncoder().encode(value)]; }
function signature(arity) { return [0x60, arity, ...Array(arity).fill(i32), 1, i32]; }
function importFunction(field, type) { return [...name('r'), ...name(field), 0, type]; }
function exportFunction(index) { return section(7, [1, ...name('body'), 0, index]); }

// The guest binary emitter imports the two child selectors first. Then come
// a leaf, four primitive reads, join, three call arities, two conditional
// forms, and three call arities that must finish without guest effects.
const helpers = [
  ['first', 1], ['second', 1], ['1', 1], ['2', 2], ['3', 2], ['4', 2], ['5', 3], ['6', 3],
  ['7', 1], ['8', 2], ['9', 3], ['a', 2], ['b', 2], ['c', 1], ['d', 2], ['e', 3],
];
const prefix = [...header, ...section(1, [3, ...signature(1), ...signature(2), ...signature(3)]),
  ...section(2, [helpers.length, ...helpers.flatMap(([field, arity]) => importFunction(field, arity - 1))]),
  ...section(3, [1, 0]), ...exportFunction(helpers.length)];
let adapter;

export function attachLiveCompiler(runtime, timing) {
  // A typed Wasm re-export can occupy an ordinary funcref table slot.
  try {
    adapter ??= new WebAssembly.Module(Uint8Array.from([...header, ...section(1, [1, ...signature(3)]),
      ...section(2, [1, ...importFunction('link', 0)]), ...exportFunction(0)]));
  } catch (error) {
    // Some embedders accept an existing module and prohibit compiling new bytes.
    if (error instanceof WebAssembly.CompileError) return;
    throw error;
  }
  const imports = {r: Object.fromEntries(helpers.map(([key]) => [key, runtime['live_' + key]]))};
  const table = runtime.rbel_live_table;
  function link(slot, start, size) {
    if (slot < 1 || slot >= table.length || start !== 3840 || size < 2 || size > 256)
      throw Error('invalid live body link request');
    const begin = timing ? performance.now() : 0;
    const body = new Uint8Array(runtime.memory.buffer, start, size);
    const bytes = Uint8Array.from([...prefix, ...section(10, [1, ...uleb(size), ...body])]);
    let replacement;
    try {
      replacement = new WebAssembly.Module(bytes);
    } catch (error) {
      if (!(error instanceof WebAssembly.CompileError)) throw error;
      runtime.rbel_live_mode(1);
      return 0;
    }
    table.set(slot, new WebAssembly.Instance(replacement, imports).exports.body);
    if (timing) timing.ms += performance.now() - begin;
    return 1;
  }
  table.set(0, new WebAssembly.Instance(adapter, {r: {link}}).exports.body);
  runtime.rbel_live_mode(2);
}

