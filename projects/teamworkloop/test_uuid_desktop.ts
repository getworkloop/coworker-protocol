// A link issued from a live frame must survive replay and host restart.
import assert from "node:assert/strict";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { startTestRoom } from "./test_room.ts";

const root = Deno.makeTempDirSync();
const base = "cwp://com.example/graphs/g7";
const uuid =
  "[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}";
const graph = new RegExp("^cwp://" + uuid + "$");
async function observe(port: number) {
  const { token, cert } = JSON.parse(
    Deno.readTextFileSync(root + "/room/dan.invite"),
  );
  const socket = await Deno.startTls(
    await Deno.connect({ hostname: "127.0.0.1", port }),
    { hostname: "launch.local", caCerts: [cert] },
  );
  const reader = socket.readable.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream()).getReader();
  let data = new TextEncoder().encode("desktop-v2 " + token + "\n");
  while (data.length) data = data.subarray(await socket.write(data));
  const links = new Map<string, string>();
  async function until(kind: string) {
    for (;;) {
      const { value } = await reader.read();
      assert(value);
      const frame = JSON.parse(value);
      if (frame[0] === "desktop-v2") {
        assert.equal(frame[11], base);
        assert.match(frame[12], graph);
        links.set("graph", frame[12]);
      }
      for (
        const [type, id, ref] of frame[0] === "conversation"
          ? [["conversations", frame[1][0], frame[1][7]]]
          : frame[0] === "message"
          ? [["messages", frame[1][2], frame[12]]]
          : []
      ) {
        assert.match(
          ref,
          new RegExp("^" + links.get("graph") + "/" + type + "/" + uuid + "$"),
        );
        links.set(type + "/" + id, ref);
      }
      if (frame[0] === kind) return;
    }
  }
  return { until, links, close: () => socket.close() };
}
try {
  Deno.env.set("TEAMWORKLOOP_GRAPH_BASE", base);
  Deno.env.delete("TEAMWORKLOOP_UUID_REFS");
  const legacy = await startTestRoom(root);
  const channel = await legacy.a.createChannel!("#refs", crypto.randomUUID());
  const old = await channel.sendMessage("existing");
  const branch = await legacy.a.createConversation(
    "refs",
    channel.ref[2],
    old.messageRef[2],
  );
  await legacy.close();
  Deno.env.set("TEAMWORKLOOP_UUID_REFS", "1");
  const saved = new Map<string, string>();
  for (const resume of [true, false]) {
    const pair = await startTestRoom(root, false, undefined, resume);
    try {
      const client = await observe(pair.port);
      try {
        await client.until("ready");
        assert(client.links.has("messages/" + old.messageRef[2]));
        assert(client.links.has("conversations/" + branch.ref[2]));
        if (resume) {
          const post = await (await pair.a.loadPack()).sendMessage("live");
          await client.until("message");
          assert(client.links.has("messages/" + post.messageRef[2]));
          for (const [key, value] of client.links) saved.set(key, value);
        } else assert.deepEqual(client.links, saved);
      } finally {
        client.close();
      }
    } finally {
      await pair.close();
    }
  }
  console.log(
    "UUID refs survived legacy upgrade, live delivery and replay after restart",
  );
} finally {
  Deno.removeSync(root, { recursive: true });
}
