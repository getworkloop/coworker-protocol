import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { printValue, readCall, storeCommand } from "./wire.ts";
import { checkpoint, commit } from "./codex_checkpoint.ts";
const here = import.meta.dirname!;
const root = Deno.makeTempDirSync();
function check(ok: unknown, label: string) {
  if (!ok) throw Error(label);
}
async function graph(...requests: unknown[][]) {
  const proc = new Deno.Command(here + "/../rbel-log/target/debug/rbel-log", {
    args: ["--project", here, root + "/launch.sqlite", "assistant"],
    stdin: "piped",
    stdout: "piped",
  }).spawn();
  const reader = proc.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
    new TextLineStream(),
  ).getReader();
  const writer = proc.stdin.getWriter();
  const results = [];
  try {
    check((await reader.read()).value === "(ready)", "startup");
    for (const req of requests) {
      await writer.write(new TextEncoder().encode(storeCommand(req) + "\n"));
      const [kind, ...values] = readCall((await reader.read()).value!);
      check(
        kind === (req[0] === "history" ? "messages" : req[0]),
        "store reply",
      );
      results.push(values);
    }
    return results;
  } finally {
    await writer.close();
    await proc.status;
  }
}
// Replay the actual hosted worker input in a fresh process. These cases
// must finish before the worker asks the provider to do anything.
async function replay(source: unknown, through: unknown, error?: string) {
  const worker = new Deno.Command(here + "/../rbel-log/target/debug/rbel-log", {
    cwd: here + "/../..",
    args: [":memory:", "areas/cwr/adapters/codex-hosted.rbel.md"],
    stdin: "piped",
    stdout: "piped",
    stderr: "piped",
  }).spawn();
  const delivery = {
    checkpoint: ["fixture", through, "cwr", "saved"],
    cwd: root,
    writable: false,
    model: "",
    room: 1,
    source,
    instructions: "instructions",
    messages: [],
    current: [],
    parent: [],
    actions: false,
  };
  const line = printValue(delivery);
  const input = worker.stdin.getWriter();
  await input.write(new TextEncoder().encode(line + "\n"));
  await input.close();
  const result = await worker.output();
  const output = new TextDecoder().decode(result.stdout).trim();
  const diagnostic = new TextDecoder().decode(result.stderr);
  check(
    error
      ? !result.success && !output && diagnostic.includes(error)
      : result.success && output === '(result "saved")',
    "replay " + line + output + diagnostic,
  );
}
async function deliver(mode = "", bad = false) {
  const result = await new Deno.Command(Deno.execPath(), {
    args: ["run", "-A", here + "/io.ts", "queued_reply", root, mode],
    env: {
      CODEX_HOME: root,
      PATH: root + ":" + Deno.env.get("PATH"),
      WRONG: bad ? "yes" : "no",
    },
    stderr: "piped",
  }).output();
  const error = new TextDecoder().decode(result.stderr);
  check(
    bad
      ? !result.success && error.includes("wrong-codex-thread")
      : result.success,
    "delivery " + mode + error,
  );
}
try {
  Deno.writeTextFileSync(
    root + "/codex",
    `#!/bin/sh
exec "${Deno.execPath()}" run -A "${here}/checkpoint_fixture.ts" "$@"
`,
    { mode: 0o700 },
  );
  await replay(65535, 65535);
  await replay(65536, 65536);
  await replay(-1, 65536, "invalid-codex-checkpoint");
  await replay(65536, -1, "invalid-codex-checkpoint");
  await replay(65535, 65536, "stale-codex-request");
  await replay(65537, 65536.5, "invalid-codex-checkpoint");
  await replay("65536", 65536, "invalid-codex-checkpoint");
  const [, , delivery] = await graph([
    "send",
    "dan",
    "context",
    "old context",
    1,
    1,
  ], [
    "ask",
    "randall",
    "one",
    "@assistant first question",
    1,
    2,
  ], ["undelivered", 65536, 0, "", 1]);
  check(
    Array.isArray(delivery[1]) && delivery[1].length === 0,
    "replayed history behind large cursor",
  );
  await deliver("pause");
  const saved = checkpoint(root, 1);
  check(
    saved?.protocol === "cwr" && saved.reply === "first reply",
    "cached reply",
  );
  const events = () => Deno.readTextFileSync(root + "/events");
  const before = events();
  await deliver();
  check(events() === before, "retry launched Codex");
  await graph(["send", "dan", "more", "missed post", 1, 3], [
    "ask",
    "randall",
    "two",
    "@assistant second question",
    1,
    4,
  ]);
  await deliver("", true);
  check(
    JSON.stringify(saved) === JSON.stringify(checkpoint(root, 1)),
    "wrong thread wrote checkpoint",
  );
  await deliver();
  const [rows, jobs] = await graph(["history", {
    member: "dan",
    conversation: 1,
  }], ["jobs"]);
  check(
    JSON.stringify(rows.map((r) => Array.isArray(r) && r[1])) ===
        JSON.stringify([
          "old context",
          "@assistant first question",
          "first reply",
          "missed post",
          "@assistant second question",
          "second reply",
        ]) && !jobs.length,
    "history",
  );
  const calls = events().trim().split("\n").map((s) => JSON.parse(s));
  const injections = calls.filter((r) => r.method === "thread/inject_items");
  check(
    injections.length === 2 &&
      calls.filter((r) => r.method === "thread/start").length === 1,
    "thread count",
  );
  const last = injections[1].params.items[1].output;
  check(
    last.includes("missed post") && !last.includes("old context"),
    "cursor",
  );
  // The deployed worker writes no protocol field. Its existing threads
  // return final agent messages and have no cwr_reply tool.
  const current = checkpoint(root, 1)!;
  commit(root, 1, { id: current.id, through: current.through });
  await graph(["ask", "dan", "three", "@assistant legacy question", 1, 5]);
  await deliver();
  const legacy = checkpoint(root, 1);
  check(
    legacy?.reply === "legacy reply" && legacy.protocol === undefined,
    "legacy resume",
  );
  console.log(
    "Passed graph restart, cached reply, wrong thread, missed context and legacy resume",
  );
} finally {
  Deno.removeSync(root, { recursive: true });
}
