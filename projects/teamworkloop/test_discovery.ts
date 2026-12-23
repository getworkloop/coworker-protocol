import { startTestRoom } from "./test_room.ts";

const root = Deno.makeTempDirSync();
try {
  const pair = await startTestRoom(root);
  try {
    const { a, b } = pair;
    const discussion = await a.createConversation("Decision", 1);
    // The first search page ends inside a post with no match.
    await discussion.sendMessage("x".repeat(400));
    const decision = "We chose an index for graph performance.";
    const posted = await discussion.sendMessage(decision);
    const fresh = await b.createConversation("Follow up", 1);
    const answer =
      await (await fresh.sendMessage("@assistant find the decision"))
        .completion;
    const citation = "[" + discussion.ref[2] + "/" + posted.messageRef[2] + "]";
    if (answer.text !== "randall " + decision + " " + citation) {
      throw Error("Missing evidence: " + answer.text);
    }
    const prompt = JSON.parse(Deno.readTextFileSync(root + "/last"));
    if (prompt.seen.includes(decision)) {
      throw Error("Evidence leaked via prompt");
    }
    console.log(answer.text);
  } finally {
    await pair.close();
  }
} finally {
  Deno.removeSync(root, { recursive: true });
}
