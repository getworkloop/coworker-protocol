import { readEvent, request as graphRequest } from "./graph_protocol.ts";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { strict as assert } from "node:assert";

const root = await Deno.makeTempDir();
const folder = root + "/room";
const worker = Deno.args.includes("--worker");
Deno.writeTextFileSync(
  root + "/codex",
  '#!/bin/sh\nexec deno run -A "' + import.meta.dirname +
    '/fake_codex.ts" "$@"' + (worker ? " --actions" : "") + "\n",
  { mode: 0o700 },
);
const lines = (stream: ReadableStream<Uint8Array>) =>
  stream.pipeThrough(new TextDecoderStream()).pipeThrough(new TextLineStream())
    .getReader();
let host: Deno.ChildProcess;
async function start() {
  host = new Deno.Command(Deno.execPath(), {
    args: [
      "run",
      "-A",
      import.meta.dirname + "/io.ts",
      "chat",
      "host",
      folder,
      "--port",
      "0",
      "--assistant",
      "--assistant-observer",
      ...(worker ? ["--actions"] : []),
    ],
    env: {
      TEAMWORKLOOP_CODEX_HOME: root,
      PATH: root + ":" + Deno.env.get("PATH"),
    },
    stdout: "piped",
  }).spawn();
  const port = Number(
    (await lines(host.stdout).read()).value?.split(" ").at(-1),
  );
  assert(port > 0);
  return async (name: string, legacy = false) => {
    const { token, cert } = JSON.parse(
      await Deno.readTextFile(folder + "/" + name + ".invite"),
    );
    const socket = await Deno.startTls(
      await Deno.connect({ hostname: "127.0.0.1", port }),
      { hostname: "launch.local", caCerts: [cert] },
    );
    const writer = socket.writable.getWriter();
    const frames = lines(socket.readable);
    const next = async () =>
      (legacy ? JSON.parse : readEvent)((await frames.read()).value!);
    const send = (line: string) =>
      writer.write(new TextEncoder().encode(line + "\n"));
    const request = async (...args: unknown[]) => {
      const [id, op, values] = args;
      if (legacy) await send(JSON.stringify(args));
      else if (op === "reactions" && Array.isArray(values)) {
        const [conversation, message, operation, emoji] = values;
        await send(
          graphRequest(
            String(id),
            operation === undefined ? "read-reactions" : "react",
            { conversation, message, operation, emoji },
          ),
        );
      } else if (op === "observations" && Array.isArray(values)) {
        const [conversation, message, version, score, reason] = values;
        await send(
          graphRequest(
            String(id),
            version === undefined ? "read-observations" : "observe",
            { conversation, message, version, score, reason },
          ),
        );
      } else {await send(
          graphRequest(String(id), "send-message", {
            text: op,
            conversation: values,
          }),
        );}
      return await next();
    };
    const read = (id: number, room = 1) =>
      request("read", "observations", [room, id]);
    await send((legacy ? "desktop-v1 " : "cwr-rbel-v1 ") + token);
    const welcome = await next();
    const history = [];
    if (legacy) {
      assert.equal(welcome[0], "desktop-v1");
      for (let i = 0; i < welcome[4]; i++) history.push(await next());
    } else if (name === "assistant-observer") {
      assert.deepEqual(welcome, ["observations-v1", "assistant"]);
    } else {
      assert(welcome[9].includes("observations-v1"));
      assert(welcome[9].includes("reactions-v1"));
      for (;;) {
        const row = await next();
        if (row[0] === "ready") break;
        if (row[0] === "message") history.push(row);
      }
    }
    return { read, send, request, next, history, close: () => socket.close() };
  };
}
async function stop() {
  try {
    host.kill();
  } catch { /* stopped */ }
  await host.status;
}
async function assertEqualsAcks() {
  // The reply can arrive before the provider drains the acknowledgments.
  for (let i = 0; i < 200; i++) {
    try {
      if (
        Deno.readTextFileSync(root + "/acks").trim().split("\n").length >= 9
      ) break;
    } catch (error) {
      if (!(error instanceof Deno.errors.NotFound)) throw error;
    }
    await new Promise((resolve) => setTimeout(resolve, 25));
  }
  assert.deepEqual(
    Deno.readTextFileSync(root + "/acks").trim().split("\n").sort(),
    ["34", "35", "36", "37", "38", "39", "40", "41", "42"],
  );
}
const timer = setTimeout(() => host.kill(), 480000);
try {
  let join = await start();
  const user = await join("randall"),
    assistant = await join("assistant-observer");
  if (worker) await user.send("(subscribe-reactions)");
  const question = await user.request(
    "post",
    "@assistant Restart complete. The recovery log is attached.",
    1,
  );
  if (worker) {
    assert.deepEqual(await user.next(), ["reaction-state", 1, question[1][2], [[
      "assistant",
      "👀",
    ]]]);
  }
  const reply = await user.next();
  assert.equal(reply[2], "assistant");
  if (worker) await assertEqualsAcks();
  const q = question[1][2], m = reply[1][2];
  const active = worker ? [["assistant", "👀"]] : [];
  const readReactions = ["recheck", "reactions", [1, q]];
  assert.deepEqual((await user.request(...readReactions))[2], active);
  const add = ["like", "reactions", [1, q, "add", "👀"]];
  const first = await user.request(...add);
  if (worker) {
    assert.deepEqual(first, ["reaction-state", 1, q, [...active, [
      "randall",
      "👀",
    ]]]);
  }
  const added = worker ? await user.next() : first;
  assert.equal(added[0], "reacted");
  assert.deepEqual((await user.request(...readReactions))[2], [...active, [
    "randall",
    "👀",
  ]]);
  const original = await assistant.read(q);
  assert.equal(original[5].length, worker ? 1 : 0);
  const note = "The log confirms the pending reply arrived exactly once.";
  const scored = await assistant.request(
    worker ? "source-1-" + q : "check",
    "observations",
    [
      1,
      q,
      original[2],
      2,
      note,
    ],
  );
  assert.equal(scored[0], "observed");
  assert.deepEqual(scored[2].slice(1), ["assistant", original[2], 2, note]);
  if (worker) assert.deepEqual(original[5], [scored[2]]);
  const v = (await user.read(m))[2];
  const watching = await join("dan");
  await watching.send("(subscribe-observations)");
  assert.deepEqual((await watching.read(m))[5], []);
  assert.deepEqual((await watching.read(m))[5], []);
  const save = ["save", "observations", [1, m, v, 1, null]];
  // Leave the response unread. A second connection witnesses the commit.
  await user.send(
    graphRequest("save", "observe", {
      conversation: 1,
      message: m,
      version: v,
      score: 1,
    }),
  );
  assert.deepEqual(await watching.next(), ["observation-changed", 1, m]);
  assert.equal((await watching.read(m))[5][0][1], "randall");
  watching.close();
  let witness;
  for (let i = 0; i < 10 && !witness; i++) {
    witness = (await assistant.read(m))[5][0];
  }
  assert(witness);
  user.close();
  assistant.close();
  await stop();
  join = await start();
  const resumed = await join("randall"), other = await join("dan");
  assert.deepEqual((await other.request(...readReactions))[2], [...active, [
    "randall",
    "👀",
  ]]);
  assert.deepEqual(await resumed.request(...add), added);
  assert.equal(
    (await resumed.request("like", "reactions", [1, q, "remove", "👀"]))[2],
    "request-id-conflict",
  );
  assert.equal(
    (await resumed.request("remove", "reactions", [1, q, "remove", "👀"]))[0],
    "reacted",
  );
  assert.deepEqual(await resumed.request(...add), added);
  assert.deepEqual((await other.request(...readReactions))[2], active);
  assert.equal(
    (await other.request("wrong", "reactions", [999, q]))[2],
    "denied",
  );
  assert.deepEqual(resumed.history.map((row) => row[1][2]), [q, m]);
  assert.deepEqual(await resumed.request(...save), [
    "observed",
    "save",
    witness,
  ]);
  assert.deepEqual((await resumed.read(m))[5], [witness]);
  assert.deepEqual((await resumed.read(q))[5], [scored[2]]);
  assert.deepEqual(witness.slice(1), ["randall", v, 1, null]);
  assert.equal(
    (await resumed.request("save", "observations", [1, m, v, 0, null]))[2],
    "request-id-conflict",
  );
  assert.equal(
    (await resumed.request("new", "observations", [1, m, v + 1, 0, null]))[2],
    "stale",
  );
  assert.equal((await resumed.read(m, 999))[2], "denied");
  assert.equal(
    (await resumed.request("wrong", "observations", [999, m, v, 1, null]))[2],
    "denied",
  );
  await other.request("save", "observations", [1, m, v, -1, null]);
  await resumed.request("later", "observations", [1, m, v, 0, null]);
  assert.deepEqual(
    (await resumed.read(m))[5].map((r: unknown[]) => [r[1], r[3]]),
    [["randall", 0], ["dan", -1], ["randall", 1]],
  );
  const legacy = await join("dan", true);
  assert.deepEqual(legacy.history.map((row) => row[1][2]), [q, m]);
  assert.equal((await legacy.request("ordinary", "+2"))[0], "message");
  assert.equal((await resumed.next())[3], "+2");
  assert.equal(Deno.readTextFileSync(root + "/calls"), "done\n");
  console.log(
    "Passed authenticated observations, lost receipt across restart, history and ordinary chat",
  );
} finally {
  clearTimeout(timer);
  await stop();
  await Deno.remove(root, { recursive: true });
}
