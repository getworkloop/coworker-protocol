import { strict as assert } from "node:assert";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { printValue, readValue } from "./wire.ts";
import { checkpoint } from "./codex_checkpoint.ts";
import { checkpointKey, WorkerTransport } from "./worker_transport.ts";

// Drive the real worker with scripted app-server events. Capture the value
// that reaches the action handler before any action-specific validation.
const folder = Deno.makeTempDirSync();
const worker = new Deno.Command(
  import.meta.dirname + "/../rbel-log/target/debug/rbel-log",
  {
    cwd: import.meta.dirname + "/../..",
    args: [":memory:", "areas/cwr/adapters/codex-hosted.rbel.md"],
    stdin: "piped",
    stdout: "piped",
  },
).spawn();
const output = worker.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
  new TextLineStream(),
).getReader();
const writer = worker.stdin.getWriter();
const input = {
  enabled: false,
  note: null,
  label: "",
  items: [],
  options: {},
  nested: [{ input: [false, null, {}, []] }],
};
const address = "@example--review";
const turn = { threadId: "thread", turnId: "turn" };
function invoke(
  id: number,
  args: unknown,
  tool = "cwr_invoke_action",
  namespace: unknown = null,
) {
  return {
    id,
    method: "item/tool/call",
    params: {
      ...turn,
      callId: String(id),
      tool,
      namespace,
      arguments: args,
    },
  };
}
function completed(item: unknown) {
  return { method: "item/completed", params: { ...turn, item } };
}
function spawn(receiverThreadIds: unknown) {
  return completed({
    type: "collabAgentToolCall",
    tool: "spawnAgent",
    status: "completed",
    receiverThreadIds,
  });
}
const events: unknown[] = [
  { id: "initialize", result: { ready: true } },
  { id: "thread/start", result: { thread: { id: "thread" } } },
  { id: "thread/inject_items", result: {} },
  { id: "turn/start", result: { turn: { id: "turn" } } },
  invoke(1, { address, input }),
  invoke(2, { address, input: [] }),
  invoke(3, { address, input: {} }),
  invoke(4, { address, input, extra: true }),
  invoke(5, { address, input: null }),
  invoke(6, { address, input }, "cwr_invoke_action", []),
  invoke(7, [["query", "term"]], "cwr_search_conversations"),
  invoke(8, {}, "cwr_list_conversations", {}),
  invoke(9, { conversation_id: 99 }, "cwr_browse_conversation"),
  invoke(10, { query: "absent" }, "cwr_search_conversations"),
  invoke(11, {}, "cwr_list_conversations"),
  invoke(12, {}, "cwr_resolve_ref"),
  invoke(13, { ref: 3087 }, "cwr_resolve_ref"),
  invoke(14, { ref: "link", conversation_id: 1887 }, "cwr_resolve_ref"),
  invoke(15, { ref: "link" }, "cwr_browse_conversation"),
  spawn([]),
  spawn("private-string"),
  spawn({ id: "private-object" }),
  spawn([false]),
  spawn(["private-invalid", null]),
  spawn(["private-spawn-only"]),
  spawn(["private-agent"]),
  completed({
    type: "subAgentActivity",
    kind: "started",
    agentThreadId: "private-agent",
  }),
  completed({
    type: "subAgentActivity",
    kind: "started",
    agentThreadId: "private-start-only",
  }),
  completed({ type: "agentMessage", phase: "final_answer", text: "done" }),
  {
    method: "turn/completed",
    params: { threadId: "thread", turn: { id: "turn", status: "completed" } },
  },
];
const mention = '@assistant "hello"\r\n(write "quoted") 🚀';
let delivery: string | undefined;
const posts: unknown[] = [];
const actions: unknown[] = [];
const updates: unknown[] = [];
const results: boolean[] = [];
const graph = "cwp://com.example/graphs/test";
const lookups: unknown[] = [];
const metrics: string[] = [];
const log = console.error;
console.error = (line) => {
  metrics.push(line);
  log(line);
};
const chain: [number, string, number, [number, string, string][]][] = [[
  1,
  "Parent",
  4,
  [[2, "Purpose", "private 🚀"]],
]];
const client = new WorkerTransport(
  folder,
  false,
  (line) => {
    const reply = JSON.parse(line);
    if (reply.method === "thread/inject_items") {
      posts.push(...reply.params.items);
    }
    if (reply.method === "turn/start") {
      assert.equal(
        checkpoint(folder, checkpointKey(1, "reviewer"))?.through,
        1001 + metrics.length,
      );
      posts.push(...reply.params.input);
    }
    if (reply.id === 10) {
      assert.equal(
        reply.result.contentItems[0].text.trimEnd(),
        '(("results" ()) ("next" null))',
      );
    }
    if (typeof reply.id === "number") results.push(reply.result.success);
  },
  () => Promise.resolve(events.length ? JSON.stringify(events.shift()) : null),
  (line) => {
    delivery ??= line;
    void writer.write(new TextEncoder().encode(line + "\n"));
  },
  async () => (await output.read()).value ?? null,
  (hash) => {
    assert.equal(hash, "history-image");
    return "aGk=";
  },
  (_room, _source, name, args) => {
    lookups.push([name, args]);
    return Promise.resolve(
      name === "cwr_search_conversations"
        ? [["results", []], ["next", null]]
        : null,
    );
  },
  graph,
);
try {
  const answer = await client.deliver(
    [
      folder,
      1,
      1002,
      "",
      "",
      "",
      [
        ["eve", "earlier", "", ["room", "message", 1000], null, 0, [[
          "photo.png",
          "image/png",
          "2",
          "history-image",
        ]]],
        ["bob", "", "", ["room", "message", 1001], null, 0, []],
      ],
      ["alice", mention, "", null, null, 0, []],
      undefined,
      null,
      3,
      "resume",
      "reviewer",
      ['Review "A"', "mention", [], undefined, undefined, chain],
    ],
    (text, detail) => updates.push([text, detail]),
    undefined,
    (room, row) => {
      actions.push([room, ...row]);
      return Promise.resolve([200, "ok"]);
    },
  );
  assert.equal(answer, "done");
  assert(delivery);
  const fields = readValue<[string, unknown][]>(delivery);
  assert(Array.isArray(fields));
  const request = Object.fromEntries(fields);
  assert.equal(request.source, 1002);
  assert(Array.isArray(request.messages));
  assert.equal(request.messages[0][3], null);
  assert.deepEqual(request.messages[1][3], ["room", "message", 1001]);
  assert.deepEqual(posts, [
    {
      type: "message",
      role: "user",
      content: [
        {
          type: "input_text",
          text: printValue([["author", "eve"], ["text", "earlier"]]),
        },
        { type: "input_image", image_url: "data:image/png;base64,aGk=" },
      ],
    },
    {
      type: "message",
      role: "user",
      content: [{
        type: "input_text",
        text: printValue([["author", "bob"], ["text", ""]]),
      }],
    },
    {
      type: "text",
      text: printValue([["author", "alice"], ["text", mention], [
        "invocation",
        Object.entries({
          graph,
          coworker: "reviewer",
          conversation_id: 1,
          title: 'Review "A"',
          message_id: 1002,
          trigger: "mention",
          intent_chain: [{
            conversation_id: 1,
            title: "Parent",
            revision: 4,
            bullets: [{ id: 2, section: "Purpose", text: "private 🚀" }],
          }],
        }),
      ]]),
    },
  ]);
  assert.equal(metrics.length, 1);
  assert.doesNotMatch(metrics[0], /private|alice|reviewer|earlier|cwp:|aGk=/);
  const metric = JSON.parse(metrics[0]);
  const serialized = (item: unknown) =>
    new TextEncoder().encode(JSON.stringify(item)).length;
  assert.equal(metric.request_bytes, serialized(posts[2]));
  assert.equal(
    metric.replay_bytes,
    serialized(posts[0]) + serialized(posts[1]),
  );
  assert.equal(metric.turn_depth, 1);
  assert.equal(metric.delivery_mode, "turn_start_text");
  assert(metric.metadata_bytes > 0 && metric.intent_bytes > 0);
  assert.equal(metric.repeated_intent_bytes, 0);
  assert.deepEqual(actions, [
    [1, 1002, 3, address, input],
    [1, 1002, 3, address, {}],
  ]);
  assert.deepEqual(lookups, [
    ["cwr_browse_conversation", { conversation_id: 99 }],
    ["cwr_search_conversations", { query: "absent" }],
    ["cwr_list_conversations", {}],
  ]);
  assert.deepEqual(results, [
    true,
    false,
    true,
    false,
    false,
    false,
    false,
    false,
    false,
    true,
    false,
    false,
    false,
    false,
    false,
  ]);
  const label = "Delegated to a coworker";
  assert.deepEqual(updates, [
    [label, [1, "coworker", label, "completed", null]],
    [label, [2, "coworker", label, "completed", null]],
    [label, [3, "coworker", label, "completed", null]],
  ]);
  // Use the saved answer on a retry. Only new turns receive provider events.
  for (const source of [1002, 1003, 1004]) {
    if (source === 1004) chain[0][2]++;
    if (source !== 1002) {
      const id = String(source);
      events.push({ id: "turn/start", result: { turn: { id } } }, {
        method: "item/completed",
        params: {
          threadId: "thread",
          turnId: id,
          item: { type: "agentMessage", phase: "final_answer", text: "done" },
        },
      }, {
        method: "turn/completed",
        params: { threadId: "thread", turn: { id, status: "completed" } },
      });
    }
    assert.equal(
      await client.deliver([
        folder,
        1,
        source,
        "",
        "",
        "",
        [],
        ["alice", mention, "", null, null, 0, []],
        undefined,
        null,
        3,
        "resume",
        "reviewer",
        ['Review "A"', "mention", [], undefined, undefined, chain],
      ], () => {}),
      "done",
    );
    assert.equal(metrics.length, source - 1001);
  }
  assert.deepEqual(metrics.map((line) => JSON.parse(line).turn_depth), [
    1,
    2,
    3,
  ]);
  assert.deepEqual(
    metrics.map((line) => JSON.parse(line).repeated_intent_bytes),
    [0, metric.intent_bytes, 0],
  );
} finally {
  console.error = log;
  await writer.close();
  await worker.status;
  Deno.removeSync(folder, { recursive: true });
}
