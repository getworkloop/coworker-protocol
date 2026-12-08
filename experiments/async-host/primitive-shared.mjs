export async function run(module, url) {
let memory;
const view = () => new DataView(memory.buffer);
const wasi = new Proxy({}, {get(_target, name) {
  if (name === "random_get") return (ptr, len) => { crypto.getRandomValues(new Uint8Array(memory.buffer, ptr, len)); return 0; };
  if (name === "args_sizes_get" || name === "environ_sizes_get") return (a, b) => { view().setUint32(a, 0, true); view().setUint32(b, 0, true); return 0; };
  if (name === "args_get" || name === "environ_get") return () => 0;
  if (name === "clock_time_get") return (_id, _precision, out) => { view().setBigUint64(out, BigInt(Date.now()) * 1000000n, true); return 0; };
  if (name === "proc_exit") return code => { throw Error("WASI exit " + code); };
  return () => 8; // BADF: this proof grants no file, process, or console access.
}});
const instance = await WebAssembly.instantiate(module, {
  wasi_snapshot_preview1: wasi,
  rbel_host: {call: (np, nl, rp, rl, out, cap) => {
    const name = new TextDecoder().decode(new Uint8Array(memory.buffer, np, nl));
    const request = new Uint8Array(memory.buffer, rp, rl);
    if (name === "debug.setup") { console.error("SETUP:", new TextDecoder().decode(request)); return 0; }
    if (name !== "http.request" || request.length > cap) return -2147483648;
    new Uint8Array(memory.buffer, out, request.length).set(request);
    return request.length;
  }}
});
const ex = instance.exports;
memory = ex.memory;
console.log("PRIMITIVE_HOST_INITIALIZING");
const host = ex.spike_primitive_host_new();
console.log("PRIMITIVE_HOST_READY");
if (!host) throw Error("could not initialize evaluator");
function evaluate(expression, resume = false) {
  const bytes = new TextEncoder().encode(expression);
  const src = ex.rbel_alloc(bytes.length), cap = 1024 * 1024, dst = ex.rbel_alloc(cap);
  try {
    new Uint8Array(memory.buffer, src, bytes.length).set(bytes);
    const n = (resume ? ex.spike_host_resume : ex.spike_host_eval)(host, src, bytes.length, dst, cap);
    if (n === -2147483648) throw Error("ABI failure");
    const result = new TextDecoder().decode(new Uint8Array(memory.buffer, dst, Math.abs(n)));
    if (n < 0) throw Error(result);
    return JSON.parse(result);
  } finally { ex.rbel_free(src, bytes.length); ex.rbel_free(dst, cap); }
}
try {
  console.log("CONTROL_RESULT", evaluate("42"));
  const first = evaluate("(+ 1 (rbel/capability \"http.request\" (list 'object (list \"url\" " + JSON.stringify(url) + "))))");
  if (first.capability !== "http.request" || first.request.url !== url) throw Error("not suspended at capability: " + JSON.stringify(first));
  const response = await fetch(first.request.url);
  const result = evaluate(await response.text(), true);
  if (result !== 42) throw Error("bad resumed value: " + JSON.stringify(result));
  return {request:first, result};
} finally { ex.spike_host_free(host); }
}
