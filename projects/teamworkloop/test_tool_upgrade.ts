import { strict as assert } from "node:assert";
import {
  checkpoint,
  commit,
  deliveryPlan,
  toolVersion,
} from "./codex_checkpoint.ts";
import { startTestRoom } from "./test_room.ts";

// Keep exercising the previous numeric tool contract for older hosts.
// test_uuid_tools.ts exercises the default contract.
Deno.env.set("TEAMWORKLOOP_UUID_REFS", "0");
const root = Deno.makeTempDirSync();
const folder = root + "/room";
const last = () => JSON.parse(Deno.readTextFileSync(root + "/last"));
const saved = (id: number) => checkpoint(folder, id)!;
try {
  let pair = await startTestRoom(root, false, undefined, true, false);
  let room: number;
  let legacy: number;
  try {
    const older = await pair.a.createChannel!("#legacy", "legacy");
    legacy = older.ref[2];
    const channel = pair.a.conversations[0];
    const parent = await channel.sendMessage("text-only parent");
    const branch = await pair.a.createConversation(
      "Follow up",
      channel.ref[2],
      parent.messageRef[2],
    );
    room = branch.ref[2];
    Deno.writeTextFileSync(root + "/disconnect-once", "");
    const recovered =
      await (await branch.sendMessage("@assistant first question")).completion;
    assert.equal(recovered.text, "Reviewed the launch.");
    await (await older.sendMessage(
      "@assistant before Justin joined",
    )).completion;
  } finally {
    await pair.close();
  }

  assert.equal(saved(room).tools, toolVersion(true, false));
  // Reopen one discovery-only thread and one older text-only thread.
  const old = { ...saved(room), tools: toolVersion(false) };
  commit(folder, room, old);
  const previous = saved(room);
  const text = { id: saved(legacy).id, through: saved(legacy).through };
  commit(folder, legacy, text);
  assert.deepEqual(deliveryPlan(previous, previous.through, true), [
    previous.through,
    "resume",
  ]);
  assert.deepEqual(deliveryPlan(previous, 0, true), [
    previous.through,
    "defer",
  ]);
  pair = await startTestRoom(root);
  try {
    const chat = pair.a.conversations.find((c) => c.ref[2] === room)!;
    await chat.sendMessage("silent context");
    const transcript = root + "/thread-" + previous.id;
    const before = Deno.readTextFileSync(transcript);
    Deno.writeTextFileSync(root + "/reuse-id", previous.id);
    for (
      const request of [
        "reuse id",
        "fail",
        "invalid reply",
        "failed turn",
      ]
    ) {
      const failed = await (await chat.sendMessage("@assistant " + request))
        .completion;
      assert.match(failed.text, /mention me again/);
      if (request === "failed turn") assert.match(failed.text, /turn failed/);
      assert.deepEqual(saved(room), previous);
      if (request === "reuse id") Deno.removeSync(root + "/reuse-id");
    }
    assert.equal(Deno.readTextFileSync(transcript), before);
    const discussion = await pair.a.createConversation("Decision", 1);
    const posted = await discussion.sendMessage(
      "We chose an index for graph performance.",
    );
    const answer =
      await (await chat.sendMessage("@assistant find the decision")).completion;
    assert.equal(
      answer.text,
      `randall We chose an index for graph performance. [${discussion.ref[2]}/${
        posted.messageRef[2]
      }]`,
    );
    const prompt = last();
    assert.match(
      prompt.seen,
      /text-only parent.*first question.*Reviewed the launch.*silent context/s,
    );
    assert.match(prompt.seen, /turn failed/);
    assert.doesNotMatch(prompt.seen, /graph performance|find the decision/);
    const upgraded = saved(room);
    assert.equal(upgraded.id, prompt.threadId);
    assert.notEqual(upgraded.id, previous.id);
    assert.equal(upgraded.tools, toolVersion(true, true));
    assert.deepEqual(deliveryPlan(upgraded, upgraded.through + 1, true, true), [
      upgraded.through,
      "resume",
    ]);
    assert.deepEqual(
      JSON.parse(
        Deno.readTextFileSync(folder + "/codex-" + room + ".json.previous"),
      ),
      previous,
    );
    assert.deepEqual(saved(legacy), text);
    const quiet = await chat.sendMessage("@assistant missing final");
    const done = await quiet.completion;
    assert.equal(done.text, "Completed without a text reply.");
    assert.deepEqual(done.work, ["work-v1", 0, "Progress only"]);
    assert.equal(saved(room).through, quiet.messageRef[2]);
    assert.equal(saved(room).reply, done.text);
  } finally {
    await pair.close();
  }

  const id = saved(room).id;
  const joined = await new Deno.Command(Deno.execPath(), {
    args: [
      "run",
      "-A",
      import.meta.dirname + "/io.ts",
      "add_member",
      folder,
      "justin",
    ],
    stdout: "null",
    stderr: "inherit",
  }).output();
  assert(joined.success);
  pair = await startTestRoom(root);
  try {
    const branch = pair.a.conversations.find((c) => c.ref[2] === room)!;
    // The active audience now includes Justin, who cannot read the source.
    const navigation = await (await branch.sendMessage("@assistant navigate"))
      .completion;
    const parent = pair.a.conversations[0];
    assert.deepEqual(JSON.parse(navigation.text), {
      conversation: {
        conversation_id: room,
        title: branch.title,
        state: "open",
        parent_conversation_id: parent.ref[2],
        parent_title: parent.title,
      },
      results: [],
      next: null,
    });
    assert.equal(last().threadId, id);
    assert.equal(last().seen.split("silent context").length, 2);
    const chat = pair.b.conversations.find((c) => c.ref[2] === legacy)!;
    await chat.sendMessage("visible to Justin");
    await (await chat.sendMessage("@assistant now")).completion;
    assert.notEqual(last().threadId, text.id);
    assert.equal(saved(legacy).protocol, "cwr");
    assert.match(last().seen, /visible to Justin/);
    assert.doesNotMatch(
      last().seen,
      /before Justin joined|Reviewed the launch/,
    );
  } finally {
    await pair.close();
  }
  console.log(
    "Passed tool upgrade, failed turn recovery, citation, restart and late join",
  );
} finally {
  Deno.removeSync(root, { recursive: true });
}
