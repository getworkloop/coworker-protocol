import assert from "node:assert/strict";
import { startTestRoom } from "./test_room.ts";

const folder = Deno.makeTempDirSync();
Deno.env.delete("TEAMWORKLOOP_UUID_REFS");
Deno.env.delete("TEAMWORKLOOP_INTENTS");
try {
  const pair = await startTestRoom(folder, false, undefined, false, false);
  try {
    const two = await pair.a.createConversation("Two", 1);
    const three = await pair.a.createConversation("Three", two.ref[2]);
    const four = await pair.a.createConversation("Four", three.ref[2]);
    const read = async (args: Record<string, unknown> = {}) => {
      const request = await four.sendMessage(
        "@assistant objective " + JSON.stringify(["cwr_read_intent", args]),
      );
      return JSON.parse((await request.completion).text);
    };
    await two.setIntent([{ section: "Purpose", text: "Publish" }, {
      section: "Context",
      text: "Friday",
    }], 0);
    const local = (await read()).results;
    assert.equal(local.length, 1);
    assert.deepEqual(local[0].bullets, []);
    assert.deepEqual((await read({ ancestors: 0 })).results, local);
    const all = (await read({ ancestors: "all" })).results;
    assert.equal(all.length, 4);
    assert.deepEqual(all[1].bullets, [[1, "Purpose", "Publish"], [
      2,
      "Context",
      "Friday",
    ]]);
    assert.deepEqual(all[2].bullets, []);
    assert.deepEqual(all.slice(-1), local);
    for (const ancestors of [1, 2, 99]) {
      assert.deepEqual(
        (await read({ ancestors })).results,
        all.slice(-1 - ancestors),
      );
    }
    const conversation_ref = all[1].conversation_ref;
    assert.match(conversation_ref, /^cwp:/);
    assert.deepEqual((await read({ conversation_ref })).results, [all[1]]);
    await two.setIntent([], all[1].revision);
    const clear = (await read({ conversation_ref })).results[0];
    assert.ok(clear.revision > all[1].revision);
    assert.deepEqual(clear.bullets, []);
    for (const ancestors of [-1, 1.5, "1", null]) {
      assert.equal((await read({ ancestors })).success, false);
    }
  } finally {
    await pair.close();
  }
} finally {
  Deno.removeSync(folder, { recursive: true });
}
