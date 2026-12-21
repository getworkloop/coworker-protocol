import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
const root = Deno.env.get("CODEX_HOME")!;
const send = (value: unknown) => console.log(JSON.stringify(value));
const log = (id: string) => root + "/thread-" + id;
if (Deno.args[0] !== "app-server") throw Error("Expected app-server");
for await (
  const line of Deno.stdin.readable.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream())
) {
  const { id, method, params } = JSON.parse(line);
  if (method === "initialize") send({ id, result: { ready: true } });
  if (method === "thread/start" || method === "thread/resume") {
    if (params.approvalPolicy !== "never" || params.sandbox !== "read-only") {
      throw Error("unsafe policy");
    }
    Deno.writeTextFileSync(root + "/request", params.developerInstructions);
    const threadId = params.threadId ?? crypto.randomUUID();
    if (method === "thread/start") {
      if (params.ephemeral !== false) throw Error("expected persistent thread");
      if (
        params.dynamicTools?.length !== 1 ||
        params.dynamicTools[0].name !== "cwr_reply"
      ) {
        throw Error("expected only the CWR reply tool");
      }
      Deno.writeTextFileSync(log(threadId), "");
    } else Deno.statSync(log(threadId));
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
    if (JSON.parse(input[0].text).text === "@assistant fail") {
      Deno.exit(1);
    }
    Deno.writeTextFileSync(
      root + "/last",
      JSON.stringify({
        threadId,
        input: JSON.parse(input[0].text),
        seen: Deno.readTextFileSync(log(threadId)),
      }),
    );
    if (
      Deno.args.includes("block") &&
      !await Deno.stat(root + "/continue").then(() => true, () => false)
    ) continue;
    Deno.writeTextFileSync(root + "/calls", "done\n", { append: true });
    send({ id, result: { turn: { id: String(id) } } });
    const body = JSON.parse(input[0].text).text;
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
      while (
        !await Deno.stat(root + "/release").then(() => true, () => false)
      ) {
        await new Promise((resolve) => setTimeout(resolve, 25));
      }
    }
    send({
      method: "item/completed",
      params: {
        threadId,
        turnId: String(id),
        item: {
          type: "agentMessage",
          phase: "final_answer",
          text: "Private draft",
        },
      },
    });
    send({
      id: 42,
      method: "item/tool/call",
      params: {
        threadId,
        turnId: String(id),
        callId: "reply",
        tool: "cwr_reply",
        arguments: {
          text: body.startsWith("@assistant\n") ? body : "Reviewed the launch.",
        },
      },
    });
    send({
      method: "turn/completed",
      params: { threadId, turn: { id: String(id), status: "completed" } },
    });
  }
}
