export async function run(module, adapterSource) {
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
    if (name === "debug.route" || name === "debug.setup") { console.error("SETUP:", new TextDecoder().decode(request)); return 0; }
    throw Error("unexpected synchronous host call: " + name);
  }}
});
const ex = instance.exports;
memory = ex.memory;
console.log("DISPATCH_HOST_INITIALIZING");
const host = ex.spike_primitive_host_new();
console.log("DISPATCH_HOST_READY");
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
  function check(condition, message) {
    if (!condition) throw Error(message);
  }
  function start(source) {
    const value = evaluate(source);
    return value;
  }
  function resume(value, fail = false, requestId = ex.spike_host_request_id(host)) {
    const input = new TextEncoder().encode(fail ? value : JSON.stringify(value));
    const src = ex.rbel_alloc(input.length), cap = 1024 * 1024, dst = ex.rbel_alloc(cap);
    try {
      new Uint8Array(memory.buffer, src, input.length).set(input);
      const operation = fail ? ex.spike_host_resume_error_checked : ex.spike_host_resume_checked;
      const n = operation(host, requestId, src, input.length, dst, cap);
      if (n === -2147483648) throw Error("ABI failure");
      const text = new TextDecoder().decode(new Uint8Array(memory.buffer, dst, Math.abs(n)));
      if (n < 0) throw Error(text);
      return JSON.parse(text);
    } finally { ex.rbel_free(src, input.length); ex.rbel_free(dst, cap); }
  }
  function invokeRaw(operation, text, capacity) {
    const input = new TextEncoder().encode(text);
    const src = ex.rbel_alloc(input.length), dst = ex.rbel_alloc(capacity);
    try {
      new Uint8Array(memory.buffer, src, input.length).set(input);
      const count = operation(host, src, input.length, dst, capacity);
      const output = count === -2147483648 ? "" :
        new TextDecoder().decode(new Uint8Array(memory.buffer, dst, Math.abs(count)));
      return { count, output };
    } finally { ex.rbel_free(src, input.length); ex.rbel_free(dst, capacity); }
  }
  function takeOutput(capacity) {
    const dst = ex.rbel_alloc(capacity);
    try {
      const count = ex.spike_host_take_output(host, dst, capacity);
      const output = count === -2147483648 ? "" :
        new TextDecoder().decode(new Uint8Array(memory.buffer, dst, Math.abs(count)));
      return { count, output };
    } finally { ex.rbel_free(dst, capacity); }
  }
  check(ex.spike_host_set_execution_mode(host, 2) === 0, "could not select reference mode");
  const modeRequest = start('(+ 1 (rbel/capability "test.echo" 0))');
  check(modeRequest.request === 0 && ex.spike_host_pending(host) === 1, "reference request did not suspend");
  check(ex.spike_host_set_execution_mode(host, 0) === -1, "mode changed while suspended");
  check(resume(0) === 1, "reference continuation produced the wrong result");
  check(ex.spike_host_set_execution_mode(host, 0) === 0, "could not restore auto mode");
  check(ex.spike_host_set_execution_mode(host, 99) === -1, "invalid mode accepted");
  check(ex.spike_host_set_execution_mode(host, 1) === 0, "could not select optimized mode");
  const optimizedRequest = start('(do (rbel/capability "test.echo" 41) (+ 1 -1))');
  check(optimizedRequest.request === 41, "optimized request did not suspend");
  check(resume(41) === 0, "optimized continuation produced the wrong result");
  check(ex.spike_host_set_execution_mode(host, 0) === 0, "could not restore auto mode after continuation");
  const short = invokeRaw(ex.spike_host_eval, '(+ 1 (rbel/capability "test.echo" 41))', 1);
  check(short.count === -2147483648 && ex.spike_host_pending(host) === 1, "short yield buffer lost suspension");
  check(takeOutput(1).count === -2147483648, "short retry unexpectedly succeeded");
  const savedRequest = JSON.parse(takeOutput(1024).output);
  check(savedRequest.request === 41, "yield output was not retained");
  const invalid = invokeRaw(ex.spike_host_resume, "{", 1024);
  check(invalid.count < 0 && invalid.count !== -2147483648 && ex.spike_host_pending(host) === 1,
    "invalid JSON consumed the pending request");
  const shortResume = invokeRaw(ex.spike_host_resume, "41", 1);
  check(shortResume.count === -2147483648 && ex.spike_host_pending(host) === 0,
    "short resume buffer did not retain completed output");
  check(takeOutput(1024).output === "42", "resume output was not retained");
  check(takeOutput(1024).count === -2147483648, "consumed output was available twice");
  let invalidRequest;
  try { start('(rbel/capability "test.echo" (fn (x) x))'); }
  catch (error) { invalidRequest = String(error); }
  check(invalidRequest?.includes("JSON encoding"), "invalid request did not fail encoding");
  check(ex.spike_host_pending(host) === 0, "invalid request left a pending suspension");
  check(evaluate("42") === 42, "evaluator was not usable after invalid request");
  evaluate("(do (set spike/saved rbel/capability) 0)");
  evaluate("(do (def spike/user-call (x) (+ 1 (rbel/capability \"test.echo\" x))) 0)");
  const aliasRequest = start("(+ 1 (spike/saved \"test.echo\" 41))");
  check(aliasRequest.capability === "test.echo" && aliasRequest.request === 41, "saved primitive did not yield");
  check(ex.spike_host_pending(host) === 1, "pending state was not reported");
  let rejected;
  try { evaluate("42"); } catch (error) { rejected = String(error); }
  check(rejected?.includes("ABI failure"), "evaluation while pending was not rejected");
  check(resume(41) === 42, "saved primitive did not resume");
  check(ex.spike_host_pending(host) === 0, "pending state was not cleared");
  rejected = undefined;
  try { resume(41); } catch (error) { rejected = String(error); }
  check(rejected?.includes("ABI failure"), "repeated resume was not rejected");
  let step = start("(spike/user-call 41)");
  check(step.capability === "test.echo" && step.request === 41, "predefined function did not yield");
  const firstResult = resume(41);
  check(firstResult === 42, "predefined function did not resume to 42");
  step = start("(do (set spike/count 0) (let a (rbel/capability \"test.echo\" 1) (do (set spike/count (+ spike/count 1)) (let b (rbel/capability \"test.echo\" 2) (list 'array a b spike/count)))))");
  check(step.request === 1, "first call did not yield");
  const firstRequestId = ex.spike_host_request_id(host);
  step = resume(10);
  check(step.request === 2, "second call did not yield");
  const secondRequestId = ex.spike_host_request_id(host);
  check(firstRequestId !== secondRequestId, "sequential requests reused an identifier");
  let staleError;
  try { resume(20, false, firstRequestId); } catch (error) { staleError = String(error); }
  check(staleError?.includes("ABI failure"), "stale response was not rejected");
  staleError = undefined;
  try { resume("stale failure", true, firstRequestId); } catch (error) { staleError = String(error); }
  check(staleError?.includes("ABI failure"), "stale failure was not rejected");
  check(ex.spike_host_request_id(host) === secondRequestId, "stale response changed the pending request");
  const secondResult = resume(20);
  check(JSON.stringify(secondResult) === "[10,20,1]", "repeated call or side-effect behavior changed");
  step = start('(cons \'array (map (fn (x) (rbel/capability "test.echo" x)) \'(1 2)))');
  check(step.capability === "test.echo" && step.request === 1, "first map callback did not yield");
  step = resume(10);
  check(step.capability === "test.echo" && step.request === 2, "second map callback did not yield");
  check(JSON.stringify(resume(20)) === "[10,20]", "map callback results changed");
  const controls = [
    ['(let f rbel/capability (+ 1 (f "test.echo" 41)))', 42],
    ['(apply rbel/capability (list "test.echo" 41))', 41],
    ['(ccc (fn (k) (+ 1 (rbel/capability "test.echo" 41))))', 42],
    ['(do (set spike/cleanup 0) (after (rbel/capability "test.echo" 41) (set spike/cleanup 1)) spike/cleanup)', 1],
    ['(do (set spike/inner 0) (thread (set spike/inner (rbel/capability "test.echo" 41))) spike/inner)', 41],
  ];
  for (const [source, expected] of controls) {
    step = start(source);
    check(step.capability === "test.echo", "control did not yield: " + source);
    check(resume(41) === expected, "control returned the wrong result: " + source);
  }
  step = start("(rbel/capability \"test.echo\" (list 'object (list \"nested\" (list 'array 1 2))))");
  check(JSON.stringify(step.request) === '{"nested":[1,2]}', "structured request changed");
  const structured = resume({ok: true, value: [3, 4]});
  check(JSON.stringify(structured) === '{"ok":true,"value":[3,4]}', "structured response changed");
  step = start('(rbel/capability "test.echo")');
  check(step.capability === "test.echo" && step.request === "", "missing argument did not use nil");
  check(resume(41) === 41, "missing-argument call did not resume");
  step = start("(rbel/capability 'test-fail 0)");
  check(step.capability === "test-fail", "symbol capability name was not preserved");
  let failure;
  try { resume("unavailable", true); } catch (error) { failure = String(error); }
  check(failure?.includes("host capability test-fail: unavailable"), "host failure was not delivered");
  check(ex.spike_host_pending(host) === 0, "host failure left a pending request");
  check(evaluate("42") === 42, "evaluator was not usable after host failure");
  step = start('(rbel/capability "test.fail" 0)');
  check(step.capability === "test.fail", "short-error case did not yield");
  const shortFailure = invokeRaw(ex.spike_host_resume_error, "unavailable", 1);
  check(shortFailure.count === -2147483648 && ex.spike_host_pending(host) === 0,
    "short error buffer did not retain completed error");
  const savedFailure = takeOutput(1024);
  check(savedFailure.count < 0 && savedFailure.output.includes("host capability test.fail: unavailable"),
    "host failure output was not retained");
  evaluate("(do " + adapterSource + " 0)");
  step = start('(cwr/adapters/openresponses/create "https://example.test/responses" "model" "hello")');
  check(step.capability === "http" && step.request.endpoint === "https://example.test/responses",
    "CWR adapter did not yield its HTTP request");
  check(step.request.body.model === "model" && step.request.body.input === "hello",
    "CWR adapter request changed");
  await new Promise(resolve => setTimeout(resolve, 1));
  const cwrResult = resume({ok: true, output: "hello back"});
  check(cwrResult.ok === true && cwrResult.output === "hello back", "CWR adapter response changed");
  return { predefinedResult: firstResult, repeatedResult: secondResult,
    savedPrimitive: "yielded and resumed", hostFailure: failure, cwrResult };
} finally { ex.spike_host_free(host); }
}
