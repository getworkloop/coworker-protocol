import { strict as assert } from "node:assert";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { DeliveryFailure, WorkerTransport } from "./worker_transport.ts";
import { checkpoint } from "./codex_checkpoint.ts";

// Script the app server, keeping the real worker, transport and checkpoint.
async function exercise(code: string, info?: unknown) {
  const folder = Deno.makeTempDirSync();
  const worker = new Deno.Command(
    import.meta.dirname + "/../rbel-log/target/debug/rbel-log",
    {
      cwd: import.meta.dirname + "/../..",
      args: [":memory:", "areas/cwr/adapters/codex-hosted.rbel.md"],
      stdin: "piped",
      stdout: "piped",
      stderr: "null",
    },
  ).spawn();
  const output = worker.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
    new TextLineStream(),
  ).getReader();
  const writer = worker.stdin.getWriter();
  const events: unknown[] = [
    { id: "initialize", result: { ready: true } },
    { id: "thread/start", result: { thread: { id: "thread" } } },
    {
      method: "turn/completed",
      params: { threadId: "thread", turn: { id: "other", status: "failed" } },
    },
    { id: "turn/start", result: { turn: { id: "turn" } } },
    {
      method: "item/completed",
      params: {
        threadId: "thread",
        turnId: "turn",
        item: { type: "agentMessage", phase: "commentary", text: "Checking." },
      },
    },
    {
      method: "turn/completed",
      params: {
        threadId: "thread",
        turn: {
          id: "turn",
          status: code === "missing_final"
            ? "completed"
            : code === "interrupted"
            ? "interrupted"
            : "failed",
          error: { message: "private provider text", codexErrorInfo: info },
        },
      },
    },
  ];
  if (code === "disconnected") events.length = info ? 0 : 4;
  const progress: string[] = [];
  let starts = 0;
  const client = new WorkerTransport(
    folder,
    false,
    (line) => {
      if (JSON.parse(line).method === "turn/start") starts++;
    },
    () =>
      Promise.resolve(events.length ? JSON.stringify(events.shift()) : null),
    (line) => {
      void writer.write(new TextEncoder().encode(line + "\n"));
    },
    async () => (await output.read()).value ?? null,
    () => "",
    async () => null,
  );
  try {
    const before = code === "disconnected" && Boolean(info);
    await assert.rejects(
      client.deliver([folder, 1, 1, "", "", "", [], [
        "alice",
        "@assistant review",
        "",
        null,
        null,
        0,
        [],
      ]], (text) => progress.push(text)),
      (e: unknown) =>
        e instanceof DeliveryFailure && e.code === code &&
        e.beforeTurn === before && !JSON.stringify(e).includes("private"),
    );
    assert.equal(starts, before ? 0 : 1);
    assert.deepEqual(progress, code === "disconnected" ? [] : ["Checking."]);
    assert.equal(checkpoint(folder, 1)?.reply, undefined);
  } finally {
    await writer.close().catch(() => {});
    await worker.status;
    Deno.removeSync(folder, { recursive: true });
  }
}
await exercise("authentication", "unauthorized");
await exercise("usage_limit", "usageLimitExceeded");
await exercise("turn_failed", { unexpected: "private" });
await exercise("interrupted");
await exercise("missing_final");
await exercise("disconnected", true);
await exercise("disconnected", false);
console.log(
  "Passed failure classification, privacy and pre-turn retry boundary",
);
