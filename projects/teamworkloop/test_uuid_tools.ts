import assert from "node:assert/strict";
import { startTestRoom } from "./test_room.ts";
const root = Deno.makeTempDirSync();
Deno.env.delete("TEAMWORKLOOP_UUID_REFS");
Deno.env.delete("TEAMWORKLOOP_GRAPH_NAMES");
Deno.env.set("TEAMWORKLOOP_GRAPH_ALIAS", "engineering");
const base = "cwp://com.example/graphs/g7";
Deno.env.set("TEAMWORKLOOP_GRAPH_BASE", base);
try {
  const pair = await startTestRoom(root, false, undefined, false);
  let branch: string, original: string, graphRef: string;
  try {
    const parent = await pair.a.createChannel!(
      "#coworkers",
      crypto.randomUUID(),
    );
    await parent.sendMessage("x".repeat(400));
    await parent.sendMessage("kite workshop");
    const ask = async (text: string) =>
      (await (await parent.sendMessage("@assistant uuid " + text)).completion)
        .text;
    const answer = await ask("handoff");

    const pending = JSON.parse(answer);
    branch = pending.conversation_ref;
    graphRef = pending.invocation_ref.split("/invocations/")[0];
    for (
      let i = 0;
      i < 600 && !await Deno.stat(root + "/holding").catch(() => null);
      i++
    ) await new Promise((resolve) => setTimeout(resolve, 50));
    const held = JSON.parse(Deno.readTextFileSync(root + "/holding"));
    assert.equal(held.invocation_ref, pending.invocation_ref);
    assert.equal(held.conversation_ref, pending.conversation_ref);
    assert.equal(held.message_ref, pending.message_ref);
    assert(held.parent_conversation_ref && held.source_message_ref);
    original = held.source_message_ref;
    assert.equal(await ask("stop " + answer), "Stopped");
    console.log(
      "PASS UUID discovery, branch edits, send, reply, retry, pending and stop",
    );
  } finally {
    await pair.close();
  }
  const names = root + "/names.json";
  Deno.env.set("TEAMWORKLOOP_GRAPH_NAMES", names);
  const configure = (review: string) =>
    Deno.writeTextFileSync(
      names,
      JSON.stringify([
        ["~@/launch/review", review],
        ["~@/launch/source", original],
        ["~@/kite", original],
      ]),
    );
  configure(branch);
  const next = await startTestRoom(root, false, undefined, false);
  try {
    const follow = await next.b.createConversation("Follow up", 1);
    const resolve = async (ref: string) => {
      const sent = await follow.sendMessage("@assistant resolve " + ref);
      return JSON.parse((await sent.completion).text);
    };
    const row = (await resolve(branch)).results[0];
    assert.equal(row.conversation_ref, branch);
    for (const name of ["~@", "~engineering"]) {
      const local = name + "/conversations/" + branch.slice(6);
      assert.deepEqual((await resolve(local)).results, [row]);
    }
    assert(row.parent_conversation_ref && row.source_message_ref);
    const source = (await resolve(row.source_message_ref)).results[0];
    assert.equal(source.conversation_ref, row.parent_conversation_ref);
    assert.equal(source.text, "kite workshop");
    assert.equal(row.source_message_ref, original);
    assert.deepEqual((await resolve("~@/launch/review")).results, [row]);
    for (const path of ["~@/launch/source", "~@/kite"]) {
      assert.deepEqual((await resolve(path)).results, [source]);
    }
    configure(row.parent_conversation_ref);
    assert.deepEqual((await resolve("~@/launch/review")).results, [row]);
    const child = next.a.conversations.find((c) =>
      c.title === "Launch review"
    )!;
    assert.deepEqual(
      (await resolve(base + "/conversations/" + child.ref[2])).results,
      [row],
    );
    const missing = await resolve(base + "/messages/999");
    assert.equal(missing.success, false);
    assert.deepEqual(
      await resolve(graphRef + "@1/conversations/" + branch.slice(6)),
      missing,
    );
    assert.deepEqual(
      await resolve("~@/messages/" + branch.slice(6)),
      missing,
    );
    console.log(
      "PASS hosted restart, source resolution, alias, wrong kind and checkpoint",
    );
  } finally {
    await next.close();
  }
  // As in test_tool_upgrade, a new member joins the conversation but
  // cannot read its earlier messages. Test the whole answer audience.
  const joined = await new Deno.Command(Deno.execPath(), {
    args: [
      "run",
      "-A",
      import.meta.dirname + "/io.ts",
      "add_member",
      root + "/room",
      "justin",
    ],
    stdout: "null",
    stderr: "inherit",
  }).output();
  assert(joined.success);
  const restarted = await startTestRoom(root, false, undefined, false);
  try {
    const chat = restarted.a.conversations.find((c) =>
      c.title === "Launch review"
    )!;
    const resolve = async (ref: string) => {
      const sent = await chat.sendMessage("@assistant resolve " + ref);
      return JSON.parse((await sent.completion).text);
    };
    const missing = await resolve("~@/launch/missing");
    assert.equal(missing.success, false);
    assert.deepEqual(await resolve(original), missing);
    assert.deepEqual(await resolve("~@/launch/source"), missing);
    const previous = (await resolve(branch)).results[0];
    assert.equal(previous.conversation_ref, branch);
    assert.equal(previous.source_message_ref, undefined);
    const rebound = (await resolve("~@/launch/review")).results[0];
    assert.equal(rebound.conversation_ref, previous.parent_conversation_ref);
    assert.notEqual(rebound.conversation_ref, branch);
    console.log(
      "PASS shared names, restart, rebinding, stable links and audience denial matching missing",
    );
  } finally {
    await restarted.close();
  }
} finally {
  Deno.removeSync(root, { recursive: true });
}
