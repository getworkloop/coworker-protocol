import { strict as assert } from "node:assert";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { printValue, readValue } from "./wire.ts";
import { WorkerTransport } from "./worker_transport.ts";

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
const events = [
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
const client = new WorkerTransport(
  folder,
  false,
  (line) => {
    const reply = JSON.parse(line);
    if (reply.method === "thread/inject_items") {
      posts.push(...reply.params.items);
    }
    if (reply.method === "turn/start") posts.push(...reply.params.input);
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
  () => assert.fail("unexpected attachment"),
  (_room, _source, name, args) => {
    lookups.push([name, args]);
    return Promise.resolve(
      name === "cwr_search_conversations"
        ? [["results", ""], ["next", ""]]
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
      2,
      "",
      "",
      "",
      [["bob", "", "", ["room", "message", 1], null, 0, []]],
      ["alice", mention, "", null, null, 0, []],
      undefined,
      null,
      3,
      "resume",
      "reviewer",
      ['Review "A"', "mention", []],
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
  assert.equal(Object.fromEntries(fields).source, 2);
  assert.deepEqual(posts, [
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
          message_id: 2,
          trigger: "mention",
        }),
      ]]),
    },
  ]);
  assert.deepEqual(actions, [
    [1, 2, 3, address, input],
    [1, 2, 3, address, {}],
  ]);
  assert.deepEqual(lookups, [
    ["cwr_browse_conversation", [["conversation_id", 99]]],
    ["cwr_search_conversations", [["query", "absent"]]],
    ["cwr_list_conversations", []],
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
  ]);
  const label = "Delegated to a coworker";
  assert.deepEqual(updates, [
    [label, [1, "coworker", label, "completed", null]],
    [label, [2, "coworker", label, "completed", null]],
    [label, [3, "coworker", label, "completed", null]],
  ]);
} finally {
  await writer.close();
  await worker.status;
  Deno.removeSync(folder, { recursive: true });
}
