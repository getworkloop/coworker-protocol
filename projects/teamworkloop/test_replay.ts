// Exercise the Desktop timeout with two readers on a disposable graph.
import { strict as assert } from "node:assert";
import { startTestRoom } from "./test_room.ts";

const root = await Deno.makeTempDir();
try {
  const room = await startTestRoom(root);
  try {
    const channels = [...room.a.conversations];
    const create = room.a.createChannel;
    assert(create);
    for (let i = channels.length; i < 21; i++) {
      channels.push(await create("#replay-" + i, "create-" + i));
    }
    const expected = channels.map(() => [] as string[]);
    for (let i = 0; i < 386; i++) {
      const index = i < 114 ? 0 : 1 + (i - 114) % (channels.length - 1);
      const body = "Replay message " + i;
      await channels[index].sendMessage(body);
      expected[index].push(body);
    }
    const join = async (name: string) => {
      const start = performance.now();
      const client = await room.open(name);
      try {
        const elapsed = performance.now() - start;
        assert(elapsed < 30000, "Exceeded Desktop startup budget");
        assert.equal(client.conversations.length, channels.length);
        for (const [i, chat] of client.conversations.entries()) {
          assert.equal(chat.ref[2], channels[i].ref[2]);
          const messages = await chat.readMessages();
          assert.deepEqual(messages.map((m) => m.text), expected[i]);
        }
        console.log("Verified replay in", Math.round(elapsed), "ms");
      } finally {
        await client.close();
      }
    };
    await Promise.all([join("randall"), join("dan")]);
  } finally {
    await room.close();
  }
} finally {
  await Deno.remove(root, { recursive: true });
}
