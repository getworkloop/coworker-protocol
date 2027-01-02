import assert from "node:assert/strict";
import { startTestRoom } from "./test_room.ts";
const folder = Deno.makeTempDirSync();
try {
  const pair = await startTestRoom(folder);
  try {
    const root = pair.a.conversations[0];
    const old = await pair.a.createConversation("Old", 1);
    const dest = await pair.a.createConversation("New", 1);
    const branch = await pair.a.createConversation("Topic", old.ref[2]);
    const child = await pair.a.createConversation("Work", branch.ref[2]);
    const names = async () =>
      (await child.readIntentChain()).before.map((x) => x.title);
    await dest.setIntent([{
      section: "Constraints",
      text: "Check the destination.",
    }], 0);
    assert.deepEqual(await names(), [root.title, "Old", "Topic", "Work"]);
    await assert.rejects(branch.previewMove(dest.ref[2]));
    const policy = folder + "/room/coordination.rbel.md";
    Deno.writeTextFileSync(
      policy,
      Deno.readTextFileSync(policy).replace(
        "'((",
        `'(("allow" "randall" 1 "move") ("deny" "assistant" ${
          dest.ref[2]
        } "send") (`,
      ),
    );
    await assert.rejects(branch.previewMove(child.ref[2]));
    const revoked = await branch.previewMove(dest.ref[2]);
    const approved = Deno.readTextFileSync(policy);
    Deno.writeTextFileSync(
      policy,
      approved.replace('"allow" "randall"', '"deny" "randall"'),
    );
    await assert.rejects(revoked.confirm("Permission was revoked"));
    Deno.writeTextFileSync(policy, approved);
    const preview = await branch.previewMove(dest.ref[2]);
    assert.deepEqual(preview.changes.map((x) => x.lost), [["send"], ["send"]]);
    assert.equal(preview.after[1].bullets[0].text, "Check the destination.");
    await preview.confirm("Protocol owns this work");
    assert.deepEqual(await names(), [root.title, "New", "Topic", "Work"]);
    assert.equal(
      (await branch.readIntentChain()).history[0].reason,
      "Protocol owns this work",
    );
    await assert.rejects(preview.confirm("Retry"));
    const question = await child.sendMessage("@assistant hello");
    await question.completion;
    const { invocation } =
      JSON.parse(Deno.readTextFileSync(folder + "/last")).input;
    const levels = invocation.intent_chain.map((level: [string, unknown][]) =>
      Object.fromEntries(level)
    );
    assert.deepEqual(levels.map((level: { title: string }) => level.title), [
      root.title,
      "New",
      "Topic",
      "Work",
    ]);
  } finally {
    await pair.close();
  }
} finally {
  Deno.removeSync(folder, { recursive: true });
}
