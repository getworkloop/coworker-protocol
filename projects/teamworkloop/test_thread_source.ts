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
  const host = await startTestRoom(root);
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
      console.log("source passed");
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
