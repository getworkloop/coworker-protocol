import { strict as assert } from "node:assert";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { startTestRoom } from "./test_room.ts";
const root = Deno.makeTempDirSync();
const encode = (s: string) => new TextEncoder().encode(s);
const ticket = (name: string) =>
  JSON.parse(Deno.readTextFileSync(root + "/room/" + name + ".invite"));
async function dial(
  port: number,
  name: string,
) {
  const { cert, token } = ticket(name);

  const socket = await Deno.startTls(
    await Deno.connect({ hostname: "127.0.0.1", port }),
    { hostname: "launch.local", caCerts: [cert] },
  );
  const reader = socket.readable.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream()).getReader();
  const send = async (line: string) => {
    let data = encode(line + "\n");
    while (data.length) data = data.subarray(await socket.write(data));
  };
  await send("resume-v1 " + token + " -");
  async function next() {
    const { value } = await reader.read();
    if (value === undefined) throw Error("closed");
    return JSON.parse(value);
  }
  return { next, send, close: () => socket.close() };
}
const timeout = setTimeout(() => {
  throw Error("source timeout");
}, 60000);
try {
  const host = await startTestRoom(root, false, undefined, true, true, true);
  try {
    const channel = host.b.conversations[0];
    const text = 'hello 🌊 "quoted"\nnext';
    const sent = await channel.sendMessage(text);
    const branch = await host.b.createConversation(
      "Source",
      channel.ref[2],
      sent.messageRef[2],
    );
    const socket = await dial(host.port, "randall");
    try {
      const welcome = await socket.next();
      assert.ok(welcome[9].includes("thread-source-v1"));
      while ((await socket.next())[0] !== "ready") { /* drain */ }
      const source = async (n: string) => {
        const id = crypto.randomUUID();
        await socket.send("thread-source-v1 " + id + " " + n);
        while (true) {
          const frame = await socket.next();
          if (frame[0] !== "thread-source-v1") continue;
          assert.equal(frame[1], id);
          return frame.slice(2);
        }
      };
      assert.deepEqual(await source("1"), ["unavailable", null]);
      assert.deepEqual(await source("999999"), ["unavailable", null]);
      assert.deepEqual(await source("2 extra"), ["invalid", null]);
      const [status, body] = await source(String(branch.ref[2]));
      assert.equal(status, "ok");
      assert.deepEqual(JSON.parse(body), {
        id: sent.messageRef[2],
        parent: 1,
        text,
        author: "dan",
        reply: 0,
        files: [],
      });
      assert.ok(welcome[9].includes("history-watch-v1"));
      const first = crypto.randomUUID(), second = crypto.randomUUID();
      const request = (kind: string, id: string, room: number, before = 0) =>
        socket.send(
          kind + " " + id + " " + String(room).padStart(9, "0") +
            String(before).padStart(9, "0"),
        );
      const read = async () => {
        while (true) {
          const frame = await socket.next();
          if (["history-page-v1", "history-watch-v1"].includes(frame[0])) {
            return frame;
          }
        }
      };
      await request("history-watch-v1", first, 1);
      const initial = await read();
      assert.deepEqual(initial.slice(0, 6), [
        "history-watch-v1",
        first,
        "ok",
        1,
        1,
        0,
      ]);
      assert.equal(initial[6][0][3], text);
      await branch.sendMessage("unrelated");
      await channel.sendMessage("next");
      const next = await read();
      assert.deepEqual(next.slice(0, 6), [
        "history-watch-v1",
        first,
        "ok",
        2,
        1,
        0,
      ]);
      assert.deepEqual(next[6].map((row: unknown[]) => row[3]), [text, "next"]);
      await request("history-watch-v1", second, branch.ref[2]);
      assert.deepEqual((await read()).slice(0, 6), [
        "history-watch-v1",
        second,
        "ok",
        1,
        branch.ref[2],
        0,
      ]);
      await socket.send("history-unwatch-v1 " + first);
      await branch.sendMessage("still active");
      assert.deepEqual((await read()).slice(0, 4), [
        "history-watch-v1",
        second,
        "ok",
        2,
      ]);
      await socket.send("history-unwatch-v1 " + second);
      await request("history-page-v1", first, 1, 1);
      const page = await read();
      assert.deepEqual(page.slice(0, 6), [
        "history-page-v1",
        first,
        "ok",
        1,
        1,
        0,
      ]);
      assert.deepEqual(page[6], initial[6]);
      await branch.sendMessage("after cancellation");
      await request("history-page-v1", first, 0);
      assert.deepEqual((await read()).slice(0, 3), [
        "history-page-v1",
        first,
        "invalid",
      ]);
      await request("history-watch-v1", first, 1);
      assert.equal((await read())[2], "ok");
      await request("history-watch-v1", second, 999999);
      const missing = await read();
      assert.ok(["error", "unavailable"].includes(missing[2]));
      assert.deepEqual(missing[6], []);
      await channel.sendMessage("no stale watch");
      await request("history-page-v1", first, 1, 1);
      assert.equal((await read())[0], "history-page-v1");
      console.log("source and live page passed");
    } finally {
      socket.close();
    }
  } finally {
    await host.close();
  }
} finally {
  clearTimeout(timeout);
  Deno.removeSync(root, { recursive: true });
}
