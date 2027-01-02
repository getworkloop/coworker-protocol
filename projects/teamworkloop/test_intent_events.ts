import assert from "node:assert/strict";
import { startTestRoom } from "./test_room.ts";

const folder = Deno.makeTempDirSync();
Deno.env.delete("TEAMWORKLOOP_UUID_REFS");
try {
  const pair = await startTestRoom(folder);
  try {
    const one = pair.a.conversations[0];
    const two = await pair.a.createConversation("Two", 1);
    const three = await pair.a.createConversation("Three", two.ref[2]);
    const turn = async (room: typeof two) => {
      await (await room.sendMessage("@assistant hello")).completion;
      const { invocation } =
        JSON.parse(Deno.readTextFileSync(folder + "/last")).input;
      assert.equal(invocation.title, room.title);
      return {
        ref: invocation.conversation_ref,
        events: (invocation.events ?? []).map((event: [string, unknown][]) =>
          Object.fromEntries(event)
        ),
      };
    };
    const first = await turn(one);
    const second = await turn(two);
    const third = await turn(three);
    assert.deepEqual([...first.events, ...second.events, ...third.events], []);
    const calls = () => Deno.readTextFileSync(folder + "/calls");
    const before = calls();
    const edit = async (room: typeof two, revision = 0) =>
      (await room.setIntent(
        [{ section: "Purpose", text: "Never in events" }],
        revision,
      )).revision;
    const latest = await edit(one, await edit(one));
    assert.equal(calls(), before);
    const event = (
      scope: string,
      conversation_ref: string,
      revision: number,
    ) => ({
      type: "intent_changed",
      scope,
      conversation_ref,
      revision,
      editor: "randall",
    });
    assert.deepEqual((await turn(three)).events, []);
    assert.deepEqual((await turn(two)).events, [
      event("parent", first.ref, latest),
    ]);
    assert.deepEqual((await turn(three)).events, []);
    assert.deepEqual((await turn(one)).events, [
      event("local", first.ref, latest),
    ]);
    const revision = await edit(two);
    await three.sendMessage("silent history");
    assert.deepEqual((await turn(three)).events, [
      event("parent", second.ref, revision),
    ]);
    assert.deepEqual((await turn(three)).events, []);
    const clear = await two.setIntent([], revision);
    const failed = await (await three.sendMessage("@assistant fail"))
      .completion;
    assert.match(failed.text, /lost the provider connection/i);
    assert.deepEqual((await turn(three)).events, [
      event("parent", second.ref, clear.revision),
    ]);
    assert.deepEqual((await turn(three)).events, []);
    const policy = folder + "/room/coordination.rbel.md";
    Deno.writeTextFileSync(
      policy,
      Deno.readTextFileSync(policy).replace(
        "'((",
        `'(("allow" "randall" 1 "move") (`,
      ),
    );
    await edit(two, clear.revision);
    await (await three.previewMove(1)).confirm("Change parent");
    assert.deepEqual((await turn(three)).events, []);
    const changed = await edit(one, latest);
    assert.deepEqual((await turn(three)).events, [
      event("parent", first.ref, changed),
    ]);
  } finally {
    await pair.close();
  }
} finally {
  Deno.removeSync(folder, { recursive: true });
}
