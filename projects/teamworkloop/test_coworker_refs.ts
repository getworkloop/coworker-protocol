import { strict as assert } from "node:assert";
import { startTestRoom } from "./test_room.ts";

const base = "cwp://com.example/graphs/g7";
// Keep exercising the previous numeric tool contract for older hosts.
// test_uuid_tools.ts exercises the default contract.
Deno.env.set("TEAMWORKLOOP_UUID_REFS", "0");
const root = Deno.makeTempDirSync();
const previous = Deno.env.get("TEAMWORKLOOP_GRAPH_BASE");
try {
  Deno.env.set("TEAMWORKLOOP_GRAPH_BASE", base);
  const pair = await startTestRoom(root);
  try {
    const parent = await pair.a.createChannel!(
      "#coworkers",
      crypto.randomUUID(),
    );
    const source = await parent.sendMessage("refs");
    const parentId = parent.ref[2], sourceId = source.messageRef[2];
    const branch = await pair.a.createConversation("refs", parentId, sourceId);
    const branchRef = base + "/conversations/" + branch.ref[2];
    const parentRef = base + "/conversations/" + parentId;
    const messageRef = base + "/messages/" + sourceId;
    const request = await branch.sendMessage("@assistant navigate");
    const browse = JSON.parse((await request.completion).text).results[0];
    const { invocation } =
      JSON.parse(Deno.readTextFileSync(root + "/last")).input;
    assert.equal(invocation.conversation_ref, branchRef);
    assert.equal(
      invocation.message_ref,
      base + "/messages/" + request.messageRef[2],
    );
    assert.equal(invocation.parent.conversation_ref, parentRef);
    assert.equal(invocation.parent.message_ref, messageRef);
    assert.equal(browse.message_ref, messageRef);
    assert.equal(browse.conversation_ref, parentRef);
    assert.equal(browse.text, "refs");

    const target = await pair.b.createConversation("Follow up", 1);
    const resolve = async (ref: string) => {
      const post = await target.sendMessage("@assistant resolve " + ref);
      return JSON.parse((await post.completion).text);
    };
    assert.deepEqual(await resolve(browse.message_ref), {
      results: [browse],
      next: null,
    });
    await branch.rename("Renamed");
    const [row] = (await resolve(invocation.conversation_ref)).results;
    assert.equal(row.title, "Renamed");
    assert.equal(row.conversation_ref, branchRef);
    assert.equal(row.parent_conversation_ref, parentRef);
    assert.equal(row.source_message_ref, messageRef);
    const missing = await resolve(base + "/conversations/9000");
    assert.equal(missing.success, false);
    for (const id of [99, 9000]) {
      assert.deepEqual(await resolve(base + "/messages/" + id), missing);
    }
    assert.deepEqual(await resolve(messageRef.replace("g7", "g8")), missing);
    assert.deepEqual(await resolve("~@/messages/" + sourceId), missing);
    console.log(
      "Invocation, browse, copied links, rename and unavailable targets passed",
    );
  } finally {
    await pair.close();
  }
} finally {
  if (previous === undefined) Deno.env.delete("TEAMWORKLOOP_GRAPH_BASE");
  else Deno.env.set("TEAMWORKLOOP_GRAPH_BASE", previous);
  Deno.removeSync(root, { recursive: true });
}
