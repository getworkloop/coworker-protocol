import { WASI } from "node:wasi";
import { readFile } from "node:fs/promises";
const wasi = new WASI({ version: "preview1", args: [], env: {}, preopens: {"/data": "experiments/async-host"} });
const module = await WebAssembly.compile(await readFile(process.argv[2] ?? "/tmp/rbel-async-spike.wasm"));
const instance = await WebAssembly.instantiate(module, { wasi_snapshot_preview1: wasi.wasiImport,
  rbel_host: {call() { throw Error("unexpected host capability"); }} });
const ex = instance.exports;
wasi.initialize({exports: {memory: ex.memory}});
const host = ex.spike_host_new();
if (!host) throw Error("host initialization failed");
function evalText(source) {
  const bytes = new TextEncoder().encode(source);
  const input = ex.rbel_alloc(bytes.length), capacity = 1024 * 1024, output = ex.rbel_alloc(capacity);
  try {
    new Uint8Array(ex.memory.buffer, input, bytes.length).set(bytes);
    const n = ex.spike_host_eval(host, input, bytes.length, output, capacity);
    if (n === -2147483648) throw Error("ABI failure");
    const result = new TextDecoder().decode(new Uint8Array(ex.memory.buffer, output, Math.abs(n)));
    if (n < 0) throw Error(result);
    return JSON.parse(result);
  } finally { ex.rbel_free(input, bytes.length); ex.rbel_free(output, capacity); }
}
try {
  const result = evalText("(let s (ops \"/data/stream-fixture.txt\" 'in) (list 'array (rbel/read-line s) (rbel/read-line s) (rbel/read-line s)))");
  if (JSON.stringify(result) !== JSON.stringify(["first line\n", "second line\n", ""])) throw Error("incorrect lines or EOF");
  console.log("FILE_STREAM_OK", JSON.stringify(result));
} finally { ex.spike_host_free(host); }
