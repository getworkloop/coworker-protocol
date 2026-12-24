import { WASI } from "node:wasi";
import { readFile } from "node:fs/promises";
const wasi = new WASI({
  version: "preview1",
  args: [],
  env: {},
  preopens: { "/data": "experiments/async-host" },
});
const module = await WebAssembly.compile(
  await readFile(process.argv[2] ?? "/tmp/rbel-async-spike.wasm"),
);
const instance = await WebAssembly.instantiate(module, {
  wasi_snapshot_preview1: wasi.wasiImport,
  rbel_host: {
    call() {
      throw Error("unexpected host capability");
    },
  },
});
const ex = instance.exports;
wasi.initialize({ exports: { memory: ex.memory } });
ex.rbel_enable_reuse();
ex.rbel_enable_text_results();
function evalText(source) {
  const bytes = new TextEncoder().encode(source);
  const input = ex.rbel_alloc(bytes.length),
    capacity = 1024 * 1024,
    output = ex.rbel_alloc(capacity);
  try {
    new Uint8Array(ex.memory.buffer, input, bytes.length).set(bytes);
    const n = ex.rbel_eval(input, bytes.length, output, capacity);
    if (n === -2147483648) throw Error("ABI failure");
    const result = new TextDecoder().decode(
      new Uint8Array(ex.memory.buffer, output, Math.abs(n)),
    );
    if (n < 0) throw Error(result);
    if (!result.startsWith("s")) throw Error("expected text");
    return result.slice(1);
  } finally {
    ex.rbel_free(input, bytes.length);
    ex.rbel_free(output, capacity);
  }
}
const first = evalText(
  '(do (set stream (bel/ops "/data/stream-fixture.txt" \'in)) (rbel/read-line stream))',
);
const second = evalText("(rbel/read-line stream)");
const eof = evalText("(rbel/read-line stream)");
if (first !== "first line\n" || second !== "second line\n" || eof !== "") {
  throw Error("incorrect lines or EOF");
}
console.log("FILE_STREAM_OK");
