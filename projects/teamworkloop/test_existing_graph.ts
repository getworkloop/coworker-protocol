import assert from "node:assert/strict";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { startTestRoom } from "./test_room.ts";
import { connectRoom } from "./remote.ts";

const root = Deno.realPathSync(Deno.makeTempDirSync());
let room = root + "/room", files = root + "/files";
const config = root + "/host.json";
const base = "cwp://com.teamworkloop.graphs/graphs/adoption";
Deno.mkdirSync(files);
Deno.writeTextFileSync(files + "/note", "before");
Deno.env.set("TEAMWORKLOOP_GRAPH_BASE", base);
Deno.env.set("TEAMWORKLOOP_CODEX_WORKSPACE", files);
Deno.env.set("TEAMWORKLOOP_PRESTART_WORKER", "0");
const deadline = setTimeout(() => {
  throw Error("Rehearsal timed out");
}, 300000);
function register(port: number, id = base) {
  Deno.writeTextFileSync(root + "/expected-workspace", files);
  Deno.writeTextFileSync(
    config,
    JSON.stringify({ room, files, port, base: id, database: "launch.sqlite" }),
    { mode: 0o600 },
  );
}
function command(...others: string[]) {
  return new Deno.Command(Deno.execPath(), {
    args: [
      "run",
      "-A",
      import.meta.dirname + "/graph_manager.ts",
      "existing",
      config,
      ...others,
    ],
    env: {
      TEAMWORKLOOP_CODEX_HOME: root,
      PATH: root + ":" + Deno.env.get("PATH"),
    },
    stdout: "piped",
    stderr: "piped",
  });
}
async function refuse(pattern: RegExp) {
  const result = await command().output();
  assert(!result.success);
  assert.match(new TextDecoder().decode(result.stderr), pattern);
}
try {
  const original = await startTestRoom(root);
  const { port } = original;
  register(port);
  const ticket = root + "/saved.invite";
  Deno.copyFileSync(room + "/randall.invite", ticket);
  Deno.copyFileSync(room + "/dan.invite", root + "/peer.invite");
  const chat = original.a.conversations[0];
  const text = "@assistant\nfinish after restart";
  let pending: number;
  try {
    await refuse(/Room already hosted/);
    await chat.sendMessage("saved history", "history", undefined, [[
      "note.bin",
      "application/octet-stream",
      "AQID",
    ]]);
    const waiting = Promise.withResolvers<void>();
    chat.onProgress((_, line) => {
      if (line.includes("Checking")) waiting.resolve();
    });
    const turn = await chat.sendMessage(text, "pending");
    turn.completion.catch(() => {});
    pending = turn.messageRef[2];
    await Promise.race([
      waiting.promise,
      turn.completion.then(() => {
        throw Error("Worker finished before interruption");
      }),
    ]);
  } finally {
    await original.close();
  }
  console.log("PASS second writer rejected, interrupted accepted work");
  Deno.writeTextFileSync(root + "/release", "");
  Deno.env.delete("TEAMWORKLOOP_GRAPH_BASE");
  Deno.env.delete("TEAMWORKLOOP_CODEX_WORKSPACE");
  for (
    const path of [room, files, room + "/graph-base", room + "/launch.sqlite"]
  ) {
    Deno.renameSync(path, path + ".away");
    try {
      await refuse(/NotFound|No such file|Unexpected graph store/);
      assert.throws(() => Deno.lstatSync(path), Deno.errors.NotFound);
    } finally {
      Deno.renameSync(path + ".away", path);
    }
  }
  register(port, base + "-wrong");
  await refuse(/Expected saved graph identity/);
  register(port);
  console.log(
    "PASS missing state and wrong identity refused without replacement",
  );
  // Start a second independent graph alongside the first on restart.
  const other = root + "/other";
  const otherBase = base + "-other";
  Deno.mkdirSync(other);
  Deno.mkdirSync(other + "/files");
  Deno.env.set("TEAMWORKLOOP_GRAPH_BASE", otherBase);
  const second = await startTestRoom(other);
  Deno.env.delete("TEAMWORKLOOP_GRAPH_BASE");
  try {
    await second.a.conversations[0].sendMessage("Other history", "other");
  } finally {
    await second.close();
  }
  const otherConfig = other + "/host.json";
  Deno.writeTextFileSync(
    otherConfig,
    JSON.stringify({
      room: other + "/room",
      files: other + "/files",
      base: otherBase,
      database: "launch.sqlite",
      port: second.port,
    }),
    { mode: 0o600 },
  );
  // The stopped fixture's next lock file marks the start of replay.
  const lock = room + "/host.lock";
  Deno.removeSync(lock);
  const starting = command().spawn();
  try {
    for (;;) {
      try {
        Deno.statSync(lock);
        break;
      } catch (error) {
        if (!(error instanceof Deno.errors.NotFound)) throw error;
        await new Promise((resolve) => setTimeout(resolve, 10));
      }
    }
  } finally {
    starting.kill();
    const stopped = await starting.output();
    assert(stopped.success, new TextDecoder().decode(stopped.stderr));
    assert.equal(stopped.stdout.length, 0);
  }
  console.log("PASS clean manager stop during replay");
  for (let i = 0; i < 3; i++) {
    if (i === 2) {
      const dest = root + "/restore";
      Deno.mkdirSync(dest);
      const copy = await new Deno.Command("cp", {
        args: ["-R", room, files, dest],
      }).output();
      assert(copy.success);
      Deno.renameSync(room, room + ".offline");
      Deno.renameSync(files, files + ".offline");
      room = dest + "/room";
      files = dest + "/files";
      register(port);
    }
    const expected = [{ id: base, port }];
    if (i === 1) expected.push({ id: otherBase, port: second.port });
    const host = command(...(i === 1 ? [otherConfig] : [])).spawn();
    const stderr = host.stderr.pipeTo(Deno.stderr.writable, {
      preventClose: true,
    });
    try {
      const reader = host.stdout.pipeThrough(new TextDecoderStream())
        .pipeThrough(new TextLineStream()).getReader();
      assert.equal(
        (await reader.read()).value,
        "Ready " + JSON.stringify(expected),
      );
      if (i === 1) {
        const otherClient = await connectRoom(
          other + "/room/dan.invite",
          "127.0.0.1",
          second.port,
        );
        try {
          assert.equal(
            (await otherClient.conversations[0].readMessages()).at(-1)?.text,
            "Other history",
          );
          console.log("PASS two registered graphs with separate histories");
        } finally {
          await otherClient.close();
        }
      }
      const client = await connectRoom(ticket, "127.0.0.1", port);
      try {
        const c = client.conversations[0];
        for (let n = 0; n < 300; n++) {
          if (
            (await c.readMessages()).some((m) =>
              m.replyToMessageRef?.[2] === pending
            )
          ) break;
          await new Promise((resolve) => setTimeout(resolve, 100));
        }
        assert(
          (await c.readMessages()).some((m) =>
            m.replyToMessageRef?.[2] === pending
          ),
          "No automatic reply",
        );
        const retry = await c.sendMessage(text, "pending");
        assert.equal(retry.messageRef[2], pending);
        assert.equal((await retry.completion).text, text);
        const history = await c.readMessages();
        assert.equal(
          history.filter((m) => m.replyToMessageRef?.[2] === pending).length,
          1,
        );
        const saved = history.find((m) => m.text === "saved history")!;
        assert.equal(
          await client.readFile!(saved.conversationRef[2], saved.ref[2], 0),
          "AQID",
        );
        assert.equal(Deno.readTextFileSync(files + "/note"), "before");
        const peer = await connectRoom(
          root + "/peer.invite",
          "127.0.0.1",
          port,
        );
        try {
          const reader = peer.conversations[0];
          assert.deepEqual(await reader.readMessages(), history);
          if (i === 2) {
            const reply =
              await (await c.sendMessage("@assistant review with help"))
                .completion;
            assert.equal(reply.text, "Reviewed the launch.");
            assert.equal(
              (await reader.readMessages()).filter((m) => m.text === reply.text)
                .length,
              1,
            );
            console.log("PASS fresh simulated reply visible to both members");
          }
        } finally {
          await peer.close();
        }
        console.log(
          "PASS",
          ["adoption", "restart", "restore"][i],
          "original invitation, history, attachment, workspace and one reply",
        );
      } finally {
        await client.close();
      }
    } finally {
      try {
        host.kill();
      } catch { /* exited */ }
      const status = await host.status;
      await stderr;
      assert(status.success, "Manager shutdown failed");
    }
  }
} finally {
  clearTimeout(deadline);
  Deno.removeSync(root, { recursive: true });
}
