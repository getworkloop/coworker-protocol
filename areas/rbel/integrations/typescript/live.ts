import { observeCodex } from "../../../cwr/integrations/typescript/context_metrics.ts";
import assert from "node:assert/strict";
import { RBel } from "./mod.ts";
import { entry, files, wasm } from "./fixture.ts";
import { denoSubprocessHost } from "./deno_subprocess.ts";

const host = observeCodex(
  denoSubprocessHost((program, args) =>
    [
      "codex",
      "/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex",
    ]
      .includes(program) && args.length === 1 && args[0] === "app-server"
  ),
);
const methods: string[] = [];
const threads = new Set<string>();
let waited = false;
const started = performance.now();
function mark(stage: string) {
  console.log(Math.round((performance.now() - started) / 1000) + "s", stage);
}
const subprocess = Object.assign(async (request: unknown) => {
  if (Array.isArray(request) && request[0] === "write" && request[2] !== "\n") {
    const { method, params } = JSON.parse(request[2]);
    if (method === "turn/start") threads.add(params.threadId);
    if (method === "turn/start") assert.deepEqual(params.input, []);
    if (method === "thread/inject_items") {
      const [call, output] = params.items;
      assert.equal(call.type, "function_call");
      assert.equal(call.name, "cwr_deliver");
      assert.equal(output.type, "function_call_output");
      assert.equal(call.call_id, output.call_id);
      assert.match(output.output, /source_message_ref/);
    }
    mark(method ?? "tool acknowledgement");
    if (method) methods.push(method);
  }
  const response = await host(request);
  if (Array.isArray(request) && request[0] === "wait" && response === "done") {
    waited = true;
  }
  return response;
}, { close: host.close });
const vm = await RBel.create(wasm, {
  sources: files,
  capabilities: { subprocess },
});
try {
  await vm.load(entry);
  mark("loaded");
  const first = await vm.evalText(
    "hello/say",
    "Remember the word kestrel. Reply only with OK.",
  );
  assert.equal(typeof first, "string");
  mark("first reply received");
  const second = await vm.evalText(
    "hello/say",
    "Which word did I ask you to remember? Reply with that word only.",
  );
  assert.match(String(second), /kestrel/i);
  assert.equal(methods.filter((m) => m === "initialize").length, 1);
  assert.equal(methods.filter((m) => m === "thread/start").length, 1);
  assert.equal(methods.filter((m) => m === "thread/inject_items").length, 2);
  assert.equal(threads.size, 1);
  await vm.eval("(do (hello/stop) t)");
  assert(waited);
  assert.equal(await vm.eval("(not codex-app-server/server)"), true);
  mark(
    "Two live turns, one initialization, one thread, history recalled, stopped.",
  );
} finally {
  await vm.close();
}
