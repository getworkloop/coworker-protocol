// Cross the adapter batch boundary on a fresh multi-room Desktop reset.
import { strict as assert } from "node:assert";
import { dialDesktop, startTestRoom } from "./test_room.ts";

Deno.env.delete("TEAMWORKLOOP_PROCESS_READS");
Deno.env.set("TEAMWORKLOOP_READER_TRACE", "1");
const root = Deno.makeTempDirSync();
const pool = Promise.withResolvers<void>();
let background = 0;
let stopped = false;
const timer = setTimeout(() => {
  if (stopped) Deno.kill(background, "SIGCONT");
  throw Error("sidebar timeout");
}, 90000);
try {
  const host = await startTestRoom(root, false, (line) => {
    if (line.startsWith("Read pool ready ")) {
      background = Number(line.split(" ").at(-1));
      pool.resolve();
    } else console.error(line);
  });
  try {
    await pool.promise;
    const rooms = host.a.conversations.map((room) => room.ref[2]);
    for (let i = rooms.length; i < 34; i++) {
      const room = await host.a.createChannel!("#sidebar-" + i, "create-" + i);
      rooms.push(room.ref[2]);
    }
    await host.a.conversations[0].sendMessage("after the index");
    const peer = await dialDesktop(root, host.port, "dan");
    try {
      const received = [];
      while (true) {
        const [kind, row, receipt] = await peer.next();
        if (kind === "ready") break;
        if (kind === "conversation") assert.equal(receipt, null);
        if (kind === "conversation" || kind === "history-index") {
          received.push([kind, row[0]]);
        }
        if (kind === "message") received.push([kind]);
      }
      assert.deepEqual(received, [
        ...rooms.map((id) => ["conversation", id]),
        ...rooms.map((id) => ["history-index", id]),
        ["message"],
      ]);

      // Cross the frame batch boundary. Every position precedes the
      // subscription barrier, including zero positions for empty rooms.
      await peer.send("subscribe-reads");
      await peer.send("subscribe-stop");
      for (const id of rooms) {
        assert.deepEqual(await peer.next(), ["read-position", id, 0]);
      }
      assert.deepEqual(await peer.next(), ["stops-ready"]);

      // A zero room number is rejected synchronously. This observes the
      // dispatch point independently of the page reader or writer speed.
      const joining = await dialDesktop(root, host.port, "dan");
      try {
        assert.equal((await joining.next())[0], "desktop-v2");
        const receipt = crypto.randomUUID();
        await peer.send("history-page-v1 " + receipt + " 000000000000000000");
        let indexed = 0;
        const drain = (async () => {
          while (true) {
            const [kind] = await joining.next();
            if (kind === "history-index") indexed++;
            if (kind === "ready") return;
          }
        })();
        assert.deepEqual((await peer.next()).slice(0, 3), [
          "history-page-v1",
          receipt,
          "invalid",
        ]);
        const atReply = indexed;
        await drain;
        assert(atReply < rooms.length, "page waited for the entire sidebar");
        assert.equal(indexed, rooms.length);
      } finally {
        joining.close();
      }

      // Put several opens behind one shared read. As soon as the first
      // greeting arrives, ask the existing client for a page. Use an ordered
      // barrier to observe dispatch independently of reader completion.
      const pending = [];
      Deno.kill(background, "SIGSTOP");
      stopped = true;
      try {
        for (let i = 0; i < 5; i++) {
          pending.push(await dialDesktop(root, host.port, "dan"));
        }
        const first = Promise.withResolvers<void>();
        let greetings = 0;
        const joins = pending.map(async (client) => {
          while (true) {
            const [kind] = await client.next();
            if (kind === "desktop-v2") {
              greetings++;
              first.resolve();
            }
            if (kind === "ready") return;
          }
        });
        Deno.kill(background, "SIGCONT");
        stopped = false;
        await first.promise;
        const id = crypto.randomUUID();
        await peer.send("history-page-v1 " + id + " 000000001000000000");
        const barrier = crypto.randomUUID();
        await peer.send("thread-source-v1 " + barrier + " 1");
        const firstReply = await peer.next();
        assert(greetings < pending.length, "dispatch waited for all greetings");
        const secondReply = await peer.next();
        const replies = [firstReply, secondReply];
        const page = replies.find(([kind]) => kind === "history-page-v1");
        assert.deepEqual(page?.slice(0, 3), ["history-page-v1", id, "ok"]);
        assert(
          replies.some(([kind, key]) =>
            kind === "thread-source-v1" && key === barrier
          ),
        );
        await Promise.all(joins);
        assert.equal(greetings, pending.length);
      } finally {
        if (stopped) Deno.kill(background, "SIGCONT");
        for (const client of pending) client.close();
      }

      // A send racing the handoff must survive a parked adapter event.
      // An ordered barrier after the acknowledgment bounds the live stream.
      const racing = await dialDesktop(root, host.port, "dan");
      try {
        assert.equal((await racing.next())[0], "desktop-v2");
        const marker = crypto.randomUUID();
        await host.a.conversations[0].sendMessage(marker);
        const barrier = crypto.randomUUID();
        await racing.send("thread-source-v1 " + barrier + " 1");
        let ready = false;
        const messages = [];
        while (true) {
          const frame = await racing.next();
          if (frame[0] === "message") messages.push(frame[3]);
          if (frame[0] === "ready") ready = true;
          if (frame[0] === "thread-source-v1" && frame[1] === barrier) break;
        }
        assert(ready);
        assert.deepEqual(messages, ["after the index", marker]);
      } finally {
        racing.close();
      }
    } finally {
      peer.close();
    }
  } finally {
    await host.close();
  }
} finally {
  clearTimeout(timer);
  Deno.removeSync(root, { recursive: true });
}
