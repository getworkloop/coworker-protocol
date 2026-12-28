import assert from "node:assert/strict";
import { startTestRoom } from "./test_room.ts";

const root = Deno.makeTempDirSync();
const summary = "Evaluate **invitations**.\nSee [results](projects/review.md).";
try {
  let branchId = 0, source = 0, parent = 0;
  let pair = await startTestRoom(root);
  try {
    const chat = pair.a.conversations[0];
    const initial = await chat.readMetadata();
    assert.deepEqual(initial, {
      conversation: chat.ref[2],
      title: chat.title,
      parent: 0,
      source: 0,
      summary: "",
      revision: 0,
      editor: "",
      canEdit: true,
    });
    const saved = await chat.setSummary(summary, 0);
    assert.deepEqual(saved, {
      ...initial,
      summary,
      revision: 1,
      editor: "randall",
    });
    const peer = pair.b.conversations[0];
    await assert.rejects(peer.setSummary("stale", 0), /stale/);
    assert.deepEqual(await peer.readMetadata(), saved);
    await assert.rejects(peer.setSummary("x".repeat(4097), 1), /Invalid/);
    parent = chat.ref[2];
    source = (await chat.sendMessage("Start here")).messageRef[2];
    const branches = [];
    for (
      const title of [
        "Invocation",
        "Metadata",
        "Desktop",
        "Discovery",
        "Verification",
      ]
    ) {
      branches.push(await pair.a.createConversation(title, parent, source));
    }
    const other = await pair.a.createChannel!("#other", "other");
    await pair.a.createConversation("Metadata", other.ref[2]);
    const branch = branches[1];
    branchId = branch.ref[2];
    const children = async () =>
      (await Promise.all(pair.a.conversations.map((c) => c.readMetadata())))
        .filter((row) => row.parent === parent).map((row) => row.conversation);
    assert.deepEqual(await children(), branches.map((c) => c.ref[2]));
    await branch.setSummary("Review [the design](design.md)", 0);
    await branch.rename("Renamed");
    assert.deepEqual(await children(), branches.map((c) => c.ref[2]));
    assert.equal((await branch.readMetadata()).source, source);
    assert.equal((await branch.readMessages()).length, 0);
  } finally {
    await pair.close();
  }

  const migration = await new Deno.Command(Deno.execPath(), {
    args: [
      "run",
      "-A",
      import.meta.dirname + "/io.ts",
      "add_member",
      root + "/room",
      "justin",
    ],
    stderr: "inherit",
  }).output();
  assert(migration.success);
  pair = await startTestRoom(root);
  try {
    const newcomer = await pair.open("justin");
    try {
      const branch = pair.a.conversations.find((c) => c.ref[2] === branchId)!;
      const other = newcomer.conversations.find((c) => c.ref[2] === branchId)!;
      const saved = await branch.readMetadata();
      assert.equal(saved.source, source);
      assert.equal(saved.parent, parent);
      assert.equal(saved.title, "Renamed");
      assert.equal(saved.summary, "Review [the design](design.md)");
      assert.deepEqual(await other.readMetadata(), { ...saved, source: 0 });
      assert.equal(other.sourceId, 0);
      await branch.rename("Updated");
      assert.equal((await other.readMetadata()).title, "Updated");
      assert.equal(other.sourceId, 0);
      const chat = pair.b.conversations[0];
      assert.equal((await chat.readMetadata()).summary, summary);
      const cleared = await chat.setSummary("", 1);
      assert.equal(cleared.summary, "");
      assert.equal(cleared.editor, "dan");
      assert.equal(cleared.revision, 2);
    } finally {
      await newcomer.close();
    }
  } finally {
    await pair.close();
  }
  pair = await startTestRoom(root);
  try {
    const cleared = await pair.a.conversations[0].readMetadata();
    assert.equal(cleared.summary, "");
    assert.equal(cleared.revision, 2);
  } finally {
    await pair.close();
  }
  console.log("Passed Summary, five branches, membership and restart");
} finally {
  Deno.removeSync(root, { recursive: true });
}
