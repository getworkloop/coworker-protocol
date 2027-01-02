import assert from "node:assert/strict";
import { ContextMetrics } from "./context_metrics.ts";
import { printValue } from "./wire.ts";

const bytes = (s: string) => new TextEncoder().encode(s).length;
function observer(lines: string[], replacement = false) {
  const metrics = new ContextMetrics(replacement, (line) => lines.push(line));
  const write = (method: string, params: unknown) =>
    metrics.write(JSON.stringify({ method, params }));
  const ack = (id: string, result: unknown) =>
    metrics.read(JSON.stringify({ id, result }));
  const notice = (method: string, params: unknown) =>
    metrics.read(JSON.stringify({ method, params }));
  return { write, ack, notice, finish: () => metrics.finish() };
}

Deno.test("silent replay, repeated and revised intent, retries and replacement", async () => {
  const lines: string[] = [];
  const threadId = "private-thread";
  const replay = { type: "message", text: "private-history 🚀" };
  const setup = observer(lines);
  setup.write("thread/start", {});
  setup.ack("thread/start", { thread: { id: threadId } });
  for (let i = 0; i < 2; i++) {
    setup.write("thread/inject_items", { threadId, items: [replay] });
    setup.ack("thread/inject_items", {});
  }
  setup.finish();
  const metadata = ["title", "private-title"];
  const intent = (
    revision: number,
  ) => ["intent_chain", [{ revision, text: 'private-(🚀) "quoted"\r\n' }]];
  const start = (revision: number, replacement = false) => {
    const client = observer(lines, replacement);
    if (replacement) {
      client.write("thread/start", {});
      client.ack("thread/start", { thread: { id: threadId } });
    }
    const text = printValue([["author", "private-user"], [
      "text",
      "private-request",
    ], ["invocation", [metadata, intent(revision)]]]);
    client.write("turn/start", { threadId, input: [{ type: "text", text }] });
    return client;
  };
  start(7).finish(); // no start acknowledgement
  for (const [index, revision] of [1, 1, 2, 2].entries()) {
    const client = start(revision, index === 3);
    const turnId = "private-turn-" + index;
    const completion = {
      threadId,
      turn: { id: turnId, status: index === 2 ? "failed" : "completed" },
    };
    if (!index) client.notice("turn/completed", completion);
    client.ack("turn/start", { turn: { id: turnId } });
    client.notice("thread/tokenUsage/updated", {
      threadId,
      turnId,
      tokenUsage: {
        modelContextWindow: 128000,
        last: {
          inputTokens: 80,
          cachedInputTokens: 60,
          outputTokens: 2,
          reasoningOutputTokens: 1,
          totalTokens: 82,
          cacheWriteInputTokens: 0,
        },
        total: { inputTokens: 500 },
      },
    });
    client.notice("thread/tokenUsage/updated", {
      threadId,
      turnId: "stale",
      tokenUsage: { last: { inputTokens: 500 } },
    });
    client.notice("item/completed", {
      threadId,
      turnId,
      item: { type: "contextCompaction" },
    });
    client.notice("turn/completed", completion);
    client.finish();
    client.finish();
  }
  await Promise.resolve();
  assert.doesNotMatch(lines.join(""), /private|digest|[a-f0-9]{64}/);
  const rows = lines.map((line) => JSON.parse(line));
  assert.deepEqual(rows.map((r) => r.turn_depth), [1, 2, 3, 1]);
  assert.deepEqual(rows.map((r) => r.replay_bytes), [
    2 * bytes(JSON.stringify(replay)),
    0,
    0,
    0,
  ]);
  assert.deepEqual(rows.map((r) => r.repeated_intent_bytes), [
    0,
    bytes(printValue(intent(1))),
    0,
    0,
  ]);
  assert.equal(rows[1].metadata_bytes, bytes(printValue(metadata)));
  assert.equal(rows[1].last_input_tokens, 80);
  assert.equal(rows[1].last_cached_tokens, 60);
  assert.equal(rows[1].last_output_tokens, 2);
  assert.equal(rows[1].last_reasoning_tokens, 1);
  assert.equal(rows[1].last_total_tokens, 82);
  assert.equal(rows[1].last_cache_write_tokens, 0);
  assert.equal(rows[1].model_context_window, 128000);
  assert.equal(rows[0].last_cache_write_tokens, undefined);
  assert.equal(rows[1].compaction_observed, 1);
  assert.equal(rows[2].outcome, "failed");
  assert.equal(rows[3].thread_state, "replacement");
});
Deno.test("synthetic pair with empty start, cold resume and lost completion", async () => {
  const lines: string[] = [];
  const client = observer(lines);
  const threadId = "private-cold";
  const earlier = '((message 1) ((text "private")))';
  const output = "((invocation_ref private) (messages (" + earlier +
    ' ((message 2) ((text "hello"))))))';
  client.write("thread/inject_items", {
    threadId,
    items: [
      { type: "function_call", name: "cwr_deliver", call_id: "private" },
      { type: "function_call_output", call_id: "private", output },
    ],
  });
  client.ack("thread/inject_items", {});
  client.write("turn/start", { threadId, input: [] });
  client.ack("turn/start", { turn: { id: "private" } });
  client.finish();
  await Promise.resolve();
  assert.equal(lines.length, 1);
  const row = JSON.parse(lines[0]);
  assert.equal(row.delivery_mode, "cwr_deliver");
  assert.equal(row.turn_depth, undefined);
  assert.equal(row.request_bytes, bytes(output));
  assert.equal(row.replay_bytes, bytes(earlier));
  assert.equal(row.outcome, "unknown");
  assert.equal(row.last_input_tokens, undefined);
  assert.doesNotMatch(lines[0], /private|hello/);
});
Deno.test("observer and logging errors stay isolated", async () => {
  const metrics = new ContextMetrics(false, () => {
    throw Error("sink offline");
  });
  metrics.write("thread/{");
  metrics.write(
    JSON.stringify({
      method: "turn/start",
      params: {
        threadId: "cold",
        input: [{ type: "text", text: "malformed" }],
      },
    }),
  );
  metrics.read("{");
  metrics.read(
    JSON.stringify({ id: "turn/start", result: { turn: { id: "t" } } }),
  );
  metrics.finish();
  await Promise.resolve();
});

Deno.test("hosted intent accounting survives a switch to cwr_deliver", async () => {
  const lines: string[] = [];
  const threadId = "private-switch";
  const metadata = ["title", "private-title"];
  const intent = ["intent_chain", [{ revision: 1, text: "private-🚀" }]];
  for (const mode of ["text", "pair", "removed"]) {
    const client = observer(lines);
    const output = printValue([
      ["author", "private-user"],
      ["text", 'private ("intent_chain" fake)'],
      ["invocation", mode === "removed" ? [metadata] : [metadata, intent]],
    ]);
    if (mode !== "text") {
      client.write("thread/inject_items", {
        threadId,
        items: [
          { type: "function_call", name: "cwr_deliver", call_id: mode },
          { type: "function_call_output", call_id: mode, output },
        ],
      });
      client.ack("thread/inject_items", {});
    }
    client.write("turn/start", {
      threadId,
      input: mode === "text" ? [{ type: "text", text: output }] : [],
    });
    client.ack("turn/start", { turn: { id: mode } });
    client.finish();
  }
  await Promise.resolve();
  const rows = lines.map((line) => JSON.parse(line));
  const size = bytes(printValue(intent));
  assert.deepEqual(rows.map((r) => r.intent_bytes), [size, size, 0]);
  assert.equal(rows[1].repeated_intent_bytes, size);
  for (const row of rows) {
    assert.equal(row.metadata_bytes, bytes(printValue(metadata)));
  }
  assert.doesNotMatch(lines.join(""), /private|fake|digest/);
});
