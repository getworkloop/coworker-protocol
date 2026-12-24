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
    if (name !== "http.request" || request.length > cap) return -2147483648;
    if (ex.rbel_enable_text_calls && request[0] !== "s".charCodeAt(0)) throw Error("expected UTF-8 request");
    new Uint8Array(memory.buffer, out, request.length).set(request);
    return request.length;
  }}
});
const ex = instance.exports;
memory = ex.memory;
ex.rbel_enable_text_calls?.();
const host = ex.spike_host_new();
if (!host) throw Error("could not initialize evaluator");
function evaluate(expression) {
  const bytes = new TextEncoder().encode(expression);
  const src = ex.rbel_alloc(bytes.length), cap = 1024 * 1024, dst = ex.rbel_alloc(cap);
  try {
    new Uint8Array(memory.buffer, src, bytes.length).set(bytes);
    const n = ex.spike_host_eval(host, src, bytes.length, dst, cap);
    if (n === -2147483648) throw Error("ABI failure");
    const result = new TextDecoder().decode(new Uint8Array(memory.buffer, dst, Math.abs(n)));
    if (n < 0) throw Error(result);
    return JSON.parse(result);
  } finally { ex.rbel_free(src, bytes.length); ex.rbel_free(dst, cap); }
}
try {
  function start(url) {
    const request = evaluate(`(do
      (set spike/resume nil)
      (ccc (fn (escape)
        (let value (ccc (fn (resume)
                     (set spike/resume resume)
                     (escape (rbel/capability "http.request" ${JSON.stringify(url)}))))
          (if (identical? value 'failed) (error 'host-failed) (+ 1 value))))))`);
    if (request !== url) throw Error("wrong capability request");
    return request;
  }
  const first = start(url);
  await new Promise(resolve => setTimeout(resolve, 10));
  const response = await fetch(first);
  const value = Number(await response.text());
  const result = evaluate("(spike/resume " + value + ")");
  if (result !== 42) throw Error("incorrect resumed result");
  const second = start("http://127.0.0.1:1/");
  let failure;
  try {
    await fetch(second);
    throw Error("request unexpectedly succeeded");
  } catch (error) {
    if (error.message === "request unexpectedly succeeded") throw error;
    try { evaluate("(spike/resume 'failed)"); } catch (belError) { failure = String(belError); }
  }
  if (!failure || !failure.includes("host-failed")) throw Error("host failure was not propagated");
  return {request: {url: first}, result, error: "host-failed"};
} finally { ex.spike_host_free(host); }
}
