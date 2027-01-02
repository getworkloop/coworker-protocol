import { coordinate, uuidHandoff, watchBranch } from "./fake_coordination.ts";
import { strict as assert } from "node:assert";
import { printValue, readValue } from "./wire.ts";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
const observe = Deno.args.includes("--actions");
const root = Deno.env.get("CODEX_HOME")!;
const send = (value: unknown) => console.log(JSON.stringify(value));
const log = (id: string) => root + "/thread-" + id;
if (Deno.args[0] !== "app-server") throw Error("Expected app-server");
let discoveryThread = "";
let script: ReturnType<typeof coordinate> | undefined;
function expectedTools(coordinator: boolean) {
  return [
    "cwr_list_actions",
    "cwr_invoke_action",
    ...(coordinator
      ? [
        "cwr_permissions",
        "cwr_send_message",
        "cwr_stop_invocation",
        "cwr_create_branch",
        "cwr_rename_branch",
        "cwr_archive_branch",
        "cwr_restore_branch",
      ]
      : []),
    "cwr_list_conversations",
    "cwr_read_intent",
    "cwr_navigate_conversation",
    "cwr_search_conversations",
    "cwr_browse_conversation",
    "cwr_resolve_ref",
    ...(coordinator && Deno.args.includes("--intents")
      ? ["cwr_create_intent", "cwr_link_intent", "cwr_trace_intent"]
      : []),
  ];
}

function advance(
  step: ReturnType<ReturnType<typeof coordinate>["next"]>,
  id: number,
) {
  if (!step.done) return tool(id, ...step.value);
  message(discoveryThread, step.value);
  send({
    method: "turn/completed",
    params: {
      threadId: discoveryThread,
      turn: { id: "turn/start", status: "completed" },
    },
  });
  script = undefined;
  discoveryThread = "";
}
function message(
  threadId: string,
  text: string,
  phase = "final_answer",
  turnId = "turn/start",
) {
  send({
    method: "item/completed",
    params: { threadId, turnId, item: { type: "agentMessage", phase, text } },
  });
}
function tool(id: number, name: string, args: unknown) {
  send({
    id,
    method: "item/tool/call",
    params: {
      threadId: discoveryThread,
      turnId: "turn/start",
      callId: String(id),
      tool: name,
      arguments: args,
    },
  });
}
for await (
  const line of Deno.stdin.readable.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream())
) {
  const { id, method, params, result } = JSON.parse(line);
  if (script && !method && id >= 100) {
    type Row = [string, string | number][];
    const page = result.success
      ? Object.fromEntries(
        readValue<[string, Row[]][]>(result.contentItems[0].text),
      )
      : null;
    if (page?.result) {
      advance(
        script.next([Object.fromEntries(page.result as unknown as Row)]),
        id + 1,
      );
      continue;
    }
    if (page && Object.fromEntries(page.results[0] ?? []).conversation_ref) {
      assert.doesNotMatch(
        JSON.stringify(page),
        /"(?:conversation|branch|message|parent_conversation|source_message|reply_message)_id"/,
      );
    }
    if (
      page?.next && page.results.length === 0 &&
      Object.fromEntries(page.next).cursor
    ) {
      tool(id + 1, "cwr_search_conversations", {
        query: "kite workshop",
        ...Object.fromEntries(page.next),
      });
      continue;
    }
    advance(
      script.next(page?.results.map((row) => Object.fromEntries(row)) ?? null),
      id + 1,
    );
    continue;
  } else if (discoveryThread && !method && id === 60) {
    const reply = result.contentItems[0].text;
    if (await Deno.stat(root + "/capture-action").catch(() => null)) {
      Deno.writeTextFileSync(root + "/action-result", reply);
      message(discoveryThread, "Action complete");
    } else message(discoveryThread, reply);
    send({
      method: "turn/completed",
      params: {
        threadId: discoveryThread,
        turn: { id: "turn/start", status: "completed" },
      },
    });
    discoveryThread = "";
    continue;
  }
  if (discoveryThread && !method && id === 57 && !result.success) {
    advance({ done: true, value: JSON.stringify(result) }, id);
    continue;
  }
  if (discoveryThread && !method && [55, 56, 57].includes(id)) {
    assert.ok(result.success);
    type Row = [string, string | number][];
    const raw = Object.fromEntries(
      readValue<[string, unknown][]>(result.contentItems[0].text),
    ) as {
      conversation?: Row;
      results: Row[];
      next: Row | null;
    };
    const page = {
      conversation: raw.conversation && Object.fromEntries(raw.conversation),
      results: raw.results.map((row) => Object.fromEntries(row)),
      next: raw.next && Object.fromEntries(raw.next),
    };
    if (
      id === 55 && !page.conversation?.source_message_id &&
      page.conversation?.source_message_ref
    ) {
      Deno.writeTextFileSync(root + "/origin", JSON.stringify(page));
      tool(56, "cwr_browse_conversation", {
        conversation_ref: page.conversation.parent_conversation_ref,
        message_ref: page.conversation.source_message_ref,
      });
      continue;
    }
    if (id === 55 && page.conversation?.source_message_id) {
      Deno.writeTextFileSync(root + "/origin", JSON.stringify(page));
      tool(56, "cwr_browse_conversation", {
        conversation_id: page.conversation.parent_conversation_id,
        message_id: page.conversation.source_message_id,
      });
      continue;
    }
    message(discoveryThread, JSON.stringify(page));
    send({
      method: "turn/completed",
      params: {
        threadId: discoveryThread,
        turn: { id: "turn/start", status: "completed" },
      },
    });
    discoveryThread = "";
    continue;
  }
  if (discoveryThread && !method && [51, 52, 53, 54].includes(id)) {
    if (!result.success) throw Error("discovery failed at " + id);
    const text = result.contentItems[0].text.trimEnd();
    const fields = readValue<[string, unknown][]>(text);
    assert.equal(printValue(fields), text);
    type Fields = [string, string | number][];
    const page = Object.fromEntries(fields) as {
      results: Fields[];
      next: Fields | null;
    };
    const results = page.results.map((row) => Object.fromEntries(row));
    const next = page.next === null ? null : Object.fromEntries(page.next);
    if (id === 51) {
      assert(
        results.some((row) => row.title === "Decision"),
        "missing discussion",
      );
      tool(52, "cwr_search_conversations", { query: "graph performance" });
    } else if (id === 52 && next) {
      assert.deepEqual(results, []);
      assert.equal(next.offset, 384);
      tool(54, "cwr_search_conversations", {
        query: "graph performance",
        ...next,
      });
    } else if (id === 52 || id === 54) {
      assert.equal(next, null);
      const { conversation_id, message_id } = results[0];
      tool(53, "cwr_browse_conversation", { conversation_id, message_id });
    } else {
      const row = results[0];
      message(
        discoveryThread,
        row.author + " " + row.text + " [" + row.conversation_id + "/" +
          row.message_id + "]",
      );
      send({
        method: "turn/completed",
        params: {
          threadId: discoveryThread,
          turn: { id: "turn/start", status: "completed" },
        },
      });
      discoveryThread = "";
    }
    continue;
  }
  if (observe && [34, 35, 36, 37, 38, 39].includes(id)) {
    if (result?.success !== false) {
      throw Error("Expected rejection");
    }
    Deno.writeTextFileSync(root + "/acks", id + "\n", { append: true });
  }
  if (observe && (id === 40 || id === 41 || id === 42)) {
    assert.doesNotMatch(result.contentItems[0].text, /\((object|array)\s/);
    if (
      !result.success ||
      !result.contentItems[0].text.includes(
        id === 40
          ? "@assistant--observe--resource"
          : id === 42
          ? "checkpoint_ref"
          : "grade_ref",
      )
    ) throw Error("Action failed " + line);
    if (
      id === 42 &&
      !/checkpoint_ref[^0-9]*[0-9]+/.test(result.contentItems[0].text)
    ) throw Error("Missing checkpoint");
    if (
      id === 40 &&
      ![
        "input",
        "@assistant--react--message",
        "emoji",
        "operation",
        "score",
        "reason",
        "output",
        "grade_ref",
        "version_ref",
        "progress",
      ].every(
        (key) => result.contentItems[0].text.includes(key),
      )
    ) throw Error("Missing action schema");
    Deno.writeTextFileSync(root + "/acks", id + "\n", { append: true });
  }
  if (method === "initialize") {
    const marker = root + "/disconnect-once";
    try {
      Deno.removeSync(marker);
      Deno.exit(1);
    } catch (e) {
      if (!(e instanceof Deno.errors.NotFound)) throw e;
    }
    send({ id, result: { ready: true } });
  }
  if (method === "thread/start" || method === "thread/resume") {
    const workspace = await Deno.readTextFile(root + "/expected-workspace")
      .catch((e) => {
        if (!(e instanceof Deno.errors.NotFound)) throw e;
        return null;
      });
    if (workspace) {
      assert.equal(params.cwd, workspace);
      assert.equal(Deno.cwd(), workspace);
    }
    const mode = workspace ? "workspace-write" : "read-only";
    if (params.approvalPolicy !== "never" || params.sandbox !== mode) {
      throw Error("unsafe policy");
    }
    Deno.writeTextFileSync(root + "/request", params.developerInstructions);
    if (
      method === "thread/start" &&
      await Deno.stat(root + "/reuse-id").then(() => true, () => false)
    ) {
      send({
        id,
        result: { thread: { id: Deno.readTextFileSync(root + "/reuse-id") } },
      });
      continue;
    }
    const threadId = params.threadId ?? crypto.randomUUID();
    if (method === "thread/start") {
      if (params.ephemeral !== false) throw Error("expected persistent thread");
      const tools = params.dynamicTools.map((tool: { name: string }) =>
        tool.name
      );
      if (Deno.args.includes("--coordination")) {
        // The first turn identifies the actor. Keep the original tools across resumes.
        Deno.writeTextFileSync(log(threadId) + ".tools", tools.join(","));
      } else {
        assert.deepEqual(
          tools,
          expectedTools(tools.includes("cwr_permissions")),
        );
      }
      const schemas = new Map<string, Record<string, unknown>>(
        params.dynamicTools.map((
          tool: { name: string; inputSchema: unknown },
        ) => [tool.name, tool.inputSchema]),
      );
      for (const schema of schemas.values()) {
        assert.equal(schema.type, "object");
        assert.equal(schema.additionalProperties, false);
      }
      assert.deepEqual(schemas.get("cwr_read_intent")?.required, []);
      assert.deepEqual(
        (schemas.get("cwr_read_intent")?.properties as Record<string, unknown>)
          .ancestors,
        {
          anyOf: [{ type: "integer", minimum: 0 }, {
            type: "string",
            enum: ["all"],
          }],
          default: 0,
        },
      );
      assert.deepEqual(schemas.get("cwr_list_conversations")?.required, []);
      assert.deepEqual(schemas.get("cwr_search_conversations")?.required, [
        "query",
      ]);
      if (
        schemas.get("cwr_browse_conversation")?.required?.toString() ===
          "conversation_ref"
      ) {
        assert.doesNotMatch(
          JSON.stringify(params.dynamicTools),
          /(conversation|branch|message)_id/,
        );
        if (schemas.has("cwr_permissions")) {
          assert.deepEqual(schemas.get("cwr_stop_invocation")?.required, [
            "conversation_ref",
            "request_id",
          ]);
        }
      } else {
        assert.deepEqual(schemas.get("cwr_browse_conversation")?.required, [
          "conversation_id",
        ]);
        assert.deepEqual(schemas.get("cwr_resolve_ref")?.required, ["ref"]);
        assert.deepEqual(schemas.get("cwr_resolve_ref")?.properties, {
          ref: { type: "string", minLength: 1 },
        });
        const index = { type: "integer", minimum: 1 };
        assert.deepEqual(
          schemas.get("cwr_navigate_conversation")?.required,
          [],
        );
        assert.deepEqual(schemas.get("cwr_navigate_conversation")?.properties, {
          conversation_id: index,
          branch_id: index,
        });
        assert.deepEqual(schemas.get("cwr_search_conversations")?.properties, {
          query: { type: "string", minLength: 1, maxLength: 128 },
          conversation_id: index,
          message_id: index,
          offset: index,
        });
      }
      if (observe) {
        assert.deepEqual(schemas.get("cwr_list_actions")?.properties, {});
      }
      Deno.writeTextFileSync(log(threadId), "");
    } else {
      assert(!("dynamicTools" in params));
      Deno.statSync(log(threadId));
    }
    send({ id, result: { thread: { id: threadId } } });
  }
  if (method === "thread/inject_items") {
    for (const item of params.items) {
      if (item.content.length > 1) {
        Deno.writeTextFileSync(
          root + "/injected",
          JSON.stringify({ thread: params.threadId, items: params.items }),
        );
      }
      Deno.writeTextFileSync(
        log(params.threadId),
        item.content[0].text + "\n",
        { append: true },
      );
    }
    send({ id, result: {} });
  }
  if (method === "turn/interrupt") {
    Deno.writeTextFileSync(root + "/interrupt", params.turnId);
    while (
      await Deno.stat(root + "/hold-interrupt").then(() => true, () => false)
    ) {
      await new Promise((resolve) => setTimeout(resolve, 10));
    }
    send({ id, result: {} });
    send({
      method: "turn/completed",
      params: {
        threadId: params.threadId,
        turn: { id: params.turnId, status: "interrupted" },
      },
    });
  }
  if (method === "turn/start") {
    const { threadId, input } = params;
    if (input.length > 1) {
      Deno.writeTextFileSync(root + "/direct", JSON.stringify(input));
    }
    type Fields = [string, string | number | Fields][];
    const post = Object.fromEntries(readValue<Fields>(input[0].text)) as {
      text: string;
      invocation?: Fields;
    };
    const invocation: Record<string, unknown> | undefined = post.invocation &&
      Object.fromEntries(post.invocation);
    if (Array.isArray(invocation?.parent)) {
      invocation.parent = Object.fromEntries(invocation.parent);
    }
    if (Deno.args.includes("--coordination")) {
      assert.equal(
        Deno.readTextFileSync(log(threadId) + ".tools"),
        expectedTools(invocation?.coworker === "assistant").join(","),
      );
    }
    if (post.text === "@assistant fail") {
      Deno.exit(1);
    }
    Deno.writeTextFileSync(
      root + "/last",
      JSON.stringify({
        threadId,
        input: { ...post, invocation },
        seen: Deno.readTextFileSync(log(threadId)),
      }),
    );
    if (
      Deno.args.includes("block") &&
      !await Deno.stat(root + "/continue").then(() => true, () => false)
    ) continue;
    Deno.writeTextFileSync(root + "/calls", "done\n", { append: true });
    send({ id, result: { turn: { id: String(id) } } });
    if (observe) {
      for (
        const [rpc, address, input] of [
          [34, "@assistant--react--message", {
            operation: "add",
            emoji: "not an emoji",
          }],
          [35, "@assistant--react--message", {
            operation: "add",
            emoji: "👀",
            actor: "randall",
          }],
          [36, "@assistant--observe--resource", { score: 1, reason: "   " }],
          [37, "@assistant--observe--resource", {
            score: 1,
            reason: "😀".repeat(1001),
          }],
          [38, "@randall--observe--resource", { score: 1 }],
          [39, "@assistant--observe--resource", {
            score: 1,
            observer: "randall",
          }],
        ]
      ) {
        send({
          id: rpc,
          method: "item/tool/call",
          params: {
            threadId,
            turnId: String(id),
            callId: String(rpc),
            tool: "cwr_invoke_action",
            arguments: { address, input },
          },
        });
      }
      send({
        id: 40,
        method: "item/tool/call",
        params: {
          threadId,
          turnId: String(id),
          callId: "discover",
          tool: "cwr_list_actions",
          arguments: {},
        },
      });
      send({
        id: 42,
        method: "item/tool/call",
        params: {
          threadId,
          turnId: String(id),
          callId: "ack",
          tool: "cwr_invoke_action",
          arguments: {
            address: "@assistant--react--message",
            input: { operation: "add", emoji: "👀" },
          },
        },
      });
      send({
        id: 41,
        method: "item/tool/call",
        params: {
          threadId,
          turnId: String(id),
          callId: "review",
          tool: "cwr_invoke_action",
          arguments: {
            address: "@assistant--observe--resource",
            input: {
              score: 2,
              reason:
                "The log confirms the pending reply arrived exactly once.",
            },
          },
        },
      });
    }
    const body = post.text;
    if (body === "@assistant watch" || invocation?.watched_conversation_ref) {
      discoveryThread = threadId;
      script = watchBranch(invocation!);
      advance(script.next(), 100);
      continue;
    }
    if (
      body === "@assistant uuid handoff" ||
      body.startsWith("@assistant uuid stop ")
    ) {
      discoveryThread = threadId;
      script = uuidHandoff(body, invocation!);
      advance(script.next(), 100);
      continue;
    }
    if (body === "@assistant uuid hold") {
      Deno.writeTextFileSync(root + "/holding", JSON.stringify(invocation));
      continue;
    }
    if (body === "@reviewer hold") {
      Deno.writeTextFileSync(root + "/holding", String(id));
      continue;
    }
    if (
      Deno.args.includes("--coordination") &&
      (["@assistant coordinate", "@assistant investigate", "@assistant revoked"]
        .includes(body) ||
        body.startsWith("@assistant check ") ||
        body.startsWith("@assistant delegate ") ||
        body.startsWith("@assistant organize ") ||
        body.startsWith("@assistant withdraw "))
    ) {
      discoveryThread = threadId;
      script = coordinate(body, invocation!);
      advance(script.next(), 100);
      continue;
    } else if (body.endsWith(" test participant action")) {
      discoveryThread = threadId;
      const [address, fields] = readValue<[string, [string, unknown][]]>(
        Deno.readTextFileSync(root + "/action"),
      );
      if (address) {
        tool(60, "cwr_invoke_action", {
          address,
          input: Object.fromEntries(fields),
        });
      } else tool(60, "cwr_list_actions", {});
      continue;
    }
    if (body.startsWith("@assistant objective ")) {
      discoveryThread = threadId;
      const [name, args] = JSON.parse(
        body.slice("@assistant objective ".length),
      );
      tool(57, name, args);
      continue;
    }
    if (body.startsWith("@assistant resolve ")) {
      discoveryThread = threadId;
      tool(57, "cwr_resolve_ref", {
        ref: body.slice("@assistant resolve ".length),
      });
      continue;
    }
    if (body === "@assistant navigate") {
      discoveryThread = threadId;
      tool(55, "cwr_navigate_conversation", {});
      continue;
    }
    if (body === "@assistant find the decision") {
      discoveryThread = threadId;
      tool(51, "cwr_list_conversations", {});
      continue;
    }
    if (body === "@assistant delay") {
      for (const text of ["\u001bprivate", 123]) {
        send({
          method: "item/completed",
          params: {
            threadId,
            turnId: String(id),
            item: { type: "agentMessage", phase: "commentary", text },
          },
        });
      }
      await new Promise((resolve) => setTimeout(resolve, 500));
    }
    if (body === "@assistant many tools") {
      for (let i = 0; i < 34; i++) {
        send({
          method: "item/completed",
          params: {
            threadId,
            turnId: String(id),
            item: {
              type: "commandExecution",
              id: "private-" + i,
              status: "failed",
              exitCode: 2,
              aggregatedOutput: "private",
            },
          },
        });
      }
    }
    if (body === "@assistant review with help") {
      const publish = (item: unknown) =>
        send({
          method: "item/completed",
          params: { threadId, turnId: String(id), item },
        });
      const call = {
        type: "collabAgentToolCall",
        status: "completed",
        receiverThreadIds: ["private-thread"],
        prompt: "private prompt",
      };
      publish({
        type: "agentMessage",
        phase: "commentary",
        text: "Reading the request.",
      });
      publish({ ...call, tool: "spawnAgent", id: "private-1" });
      publish({
        type: "subAgentActivity",
        kind: "started",
        agentThreadId: "private-thread",
        agentPath: "private-path",
      });
      publish({ ...call, tool: "wait", id: "private-2" });
      publish({
        type: "commandExecution",
        id: "private-3",
        status: "completed",
        command: "private command",
      });
      publish({
        type: "agentMessage",
        phase: "commentary",
        text: "Checking the review.",
      });
    }
    if (body === "@assistant hold" || body.startsWith("@assistant\n")) {
      const item = {
        type: "commandExecution",
        id: "private-id",
        command: "private command",
        aggregatedOutput: "private output",
      };
      for (const turnId of ["unrelated", String(id)]) {
        send({ method: "item/started", params: { threadId, turnId, item } });
        send({
          method: "item/completed",
          params: {
            threadId,
            turnId,
            item: { ...item, status: "failed", exitCode: 2 },
          },
        });
      }
    }
    if (body === "@assistant hold") {
      send({
        method: "item/completed",
        params: {
          threadId,
          turnId: String(id),
          item: { type: "agentMessage", phase: "commentary", text: "Holding" },
        },
      });
      continue;
    }
    if (body.startsWith("@assistant\n")) {
      send({
        method: "item/completed",
        params: {
          threadId,
          turnId: String(id),
          item: {
            type: "agentMessage",
            phase: "commentary",
            text: "Checking…",
          },
        },
      });
    }
    if (
      body.startsWith("@assistant\n") || body === "@assistant wait" ||
      body === "@reviewer wait"
    ) {
      while (
        !await Deno.stat(root + "/release").then(() => true, () => false)
      ) {
        await new Promise((resolve) => setTimeout(resolve, 25));
      }
    }
    if (body === "@assistant missing final") {
      message(threadId, "Progress only", "commentary");
      message(threadId, "Private draft", "draft");
    } else {
      message(
        threadId,
        body === "@reviewer investigate"
          ? "Reviewer found a blocker"
          : body === "@assistant invalid reply"
          ? "invalid\u001breply"
          : body.startsWith("@assistant\n")
          ? body
          : "Reviewed the launch.",
      );
    }
    message(threadId, "Unrelated turn", "final_answer", "another-turn");
    message("another-thread", "Unrelated thread");
    send({
      method: "turn/completed",
      params: {
        threadId,
        turn: {
          id: String(id),
          status: body === "@assistant failed turn" ? "failed" : "completed",
        },
      },
    });
  }
}
