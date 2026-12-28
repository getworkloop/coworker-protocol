import { strict as assert } from "node:assert";
import { startTestRoom } from "./test_room.ts";

// Keep exercising the previous numeric tool contract for older hosts.
// test_uuid_tools.ts exercises the default contract.
Deno.env.set("TEAMWORKLOOP_UUID_REFS", "0");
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

    const parent = await a.createChannel!("#coworkers", crypto.randomUUID());
    await parent.setSummary("Find [branches](guide.md)", 0);
    const parentId = parent.ref[2];
    const source = await parent.sendMessage("Start discovery here");
    const sourceId = source.messageRef[2];
    const branches: (typeof parent)[] = [];
    for (
      const title of [
        "invocation context",
        "conversation metadata",
        "desktop experience",
        "coworker discovery tools",
        "end-to-end verification",
      ]
    ) {
      branches.push(await a.createConversation(title, parentId, sourceId));
    }
    await a.createConversation(branches[3].title, a.conversations[0].ref[2]);
    const navigate = async (room: typeof parent) => {
      const reply = await (await room.sendMessage("@assistant navigate"))
        .completion;
      return JSON.parse(reply.text);
    };
    const checkBranches = async (archived?: typeof parent) => {
      assert.deepEqual(await navigate(parent), {
        conversation: {
          conversation_id: parentId,
          title: parent.title,
          state: "open",
          summary: "Find [branches](guide.md)",
        },
        results: branches.map((branch) => ({
          conversation_id: branch.ref[2],
          title: branch.title,
          state: branch === archived ? "archived" : "open",
        })),
        next: null,
      });
    };
    await checkBranches();
    const branch = branches[3];
    await branch.archive();
    await checkBranches(branch);
    await branch.restore();
    await branch.rename("Renamed");
    await checkBranches();
    const evidence = await navigate(branch);
    assert.deepEqual(JSON.parse(Deno.readTextFileSync(root + "/origin")), {
      conversation: {
        conversation_id: branch.ref[2],
        title: "Renamed",
        state: "open",
        parent_conversation_id: parentId,
        parent_title: parent.title,
        source_message_id: sourceId,
      },
      results: [],
      next: null,
    });
    assert.deepEqual(evidence.results[0], {
      conversation_id: parentId,
      title: parent.title,
      state: "open",
      message_id: sourceId,
      author: "randall",
      text: "Start discovery here",
    });
    console.log("Five empty branches, rename and source citation passed");
  } finally {
    await pair.close();
  }
} finally {
  Deno.removeSync(root, { recursive: true });
}
