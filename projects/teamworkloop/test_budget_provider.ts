// Script the provider protocol only. Ask the running worker to execute every
// request. Neither the branch title nor the charge is supplied by the script.
import assert from "node:assert/strict";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { readValue } from "./wire.ts";

type Pairs = [string, unknown][];
const actions = {
  read: "@assistant--read--budget",
  create: "@assistant--create--budget",
  title: "@assistant--read--budgeted_title",
};
const records = Deno.env.get("CODEX_HOME") + "/budget-actions.jsonl";
const stream = Deno.stdin.readable.pipeThrough(new TextDecoderStream())
  .pipeThrough(new TextLineStream()).getReader();
const send = (value: unknown) => console.log(JSON.stringify(value));
async function next() {
  const { value, done } = await stream.read();
  return done ? undefined : JSON.parse(value);
}

assert.equal(Deno.args[0], "app-server");
let serial = 100;
while (true) {
  const frame = await next();
  if (!frame) break;
  const { id, method, params } = frame;
  if (method === "initialize") {
    send({ id, result: { ready: true } });
  } else if (method === "thread/start" || method === "thread/resume") {
    assert.equal(params.sandbox, "read-only");
    assert.equal(params.approvalPolicy, "never");
    if (method === "thread/start") {
      const tools = params.dynamicTools.map((t: { name: string }) => t.name);
      assert(tools.includes("cwr_invoke_action"));
      assert(tools.includes("cwr_list_actions"));
    }
    const thread = { id: params.threadId ?? crypto.randomUUID() };
    send({ id, result: { thread } });
  } else if (method === "thread/inject_items") {
    send({ id, result: {} });
  } else if (method === "turn/start") {
    const threadId = params.threadId, turnId = String(id);
    send({ id, result: { turn: { id: turnId } } });

    const call = async (tool: string, args: unknown) => {
      const id = ++serial;
      send({
        id,
        method: "item/tool/call",
        params: { threadId, turnId, callId: String(id), tool, arguments: args },
      });
      const rpc = await next();
      assert.equal(rpc.id, id);
      const wire = rpc.result.contentItems[0].text;
      return Object.fromEntries(readValue<Pairs>(wire));
    };

    const post = Object.fromEntries(readValue<Pairs>(params.input[0].text));
    const prefix = "@assistant budget ";
    const message = String(post.text);
    assert(message.startsWith(prefix));
    const requests: [keyof typeof actions, object][] = JSON.parse(
      message.slice(prefix.length),
    );
    const list = await call("cwr_list_actions", {});
    assert.equal(list.status_code, 200);
    const refs = new Map<string, string>();
    for (const row of list.result as Pairs[]) {
      const { address, action_ref } = Object.fromEntries(row);
      if (!Object.values(actions).includes(String(address))) continue;
      assert.match(String(action_ref), /^cwp:\/\//);
      refs.set(String(address), String(action_ref));
    }
    assert(refs.has(actions.read) && refs.has(actions.create));
    const listed = refs.has(actions.title);
    const results = [];
    for (const [operation, input] of requests) {
      // The first call uses discovery. Replays use the canonical address.
      const target = actions[operation];
      const address = refs.get(target) ?? target;
      refs.delete(target);
      const { status_code, result } = await call("cwr_invoke_action", {
        address,
        input,
      });
      const body: Record<string, unknown> = Array.isArray(result)
        ? Object.fromEntries(result)
        : { error: result };
      results.push({ status_code, body });
    }

    // The test reads receipts privately. The room sees the first outcome only.
    const receipt = JSON.stringify({ titleListed: listed, results });
    Deno.writeTextFileSync(records, receipt + "\n", { append: true });
    const { status_code, body } = results[0];
    const text = status_code === 200
      ? body.title ?? body.state ?? JSON.stringify(body)
      : String(status_code);
    send({
      method: "item/completed",
      params: {
        threadId,
        turnId,
        item: { type: "agentMessage", phase: "final_answer", text },
      },
    });
    send({
      method: "turn/completed",
      params: { threadId, turn: { id: turnId, status: "completed" } },
    });
  }
}
