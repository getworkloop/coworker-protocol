// Cross the adapter batch boundary on a fresh multi-room Desktop reset.
import { strict as assert } from "node:assert";
import { dialDesktop, startTestRoom } from "./test_room.ts";

Deno.env.delete("TEAMWORKLOOP_PROCESS_READS");
Deno.env.set("TEAMWORKLOOP_READER_TRACE", "1");
const root = Deno.makeTempDirSync();
const pool = Promise.withResolvers<void>();
const timer = setTimeout(() => {
  throw Error("sidebar timeout");
}, 90000);
try {
  const host = await startTestRoom(root, false, (line) => {
    if (line.startsWith("Read pool ready ")) pool.resolve();
    else console.error(line);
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
